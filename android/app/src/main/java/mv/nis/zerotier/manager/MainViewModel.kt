package mv.nis.zerotier.manager

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

class MainViewModel(application: Application) : AndroidViewModel(application) {

    data class UiState(
        val hasToken: Boolean = false,
        val tokenDialog: Boolean = false,
        val tokenTesting: Boolean = false,
        val tokenValidated: Boolean = false,
        val tokenMessage: String? = null,
        val tokenMessageGood: Boolean = false,
        val networks: List<Network> = emptyList(),
        val loadingNetworks: Boolean = false,
        val networksError: String? = null,
        val selected: Network? = null,
        val members: List<Member> = emptyList(),
        val loadingMembers: Boolean = false,
        val membersError: String? = null,
        val pendingNode: String? = null,
        val banner: Boolean = false,
        val locked: Boolean = false,
        val lockMessage: String? = null,
        val lockCanBypass: Boolean = false,
        val sort: SortMode = SortMode.Name,
        val query: String = "",
        val searching: Boolean = false,
    )

    private val context = application.applicationContext
    private val api: ApiClient? = runCatching { ApiClient() }.getOrNull()

    private val _state = MutableStateFlow(UiState())
    val state = _state.asStateFlow()

    private val _messages = MutableSharedFlow<String>(extraBufferCapacity = 8)
    val messages = _messages.asSharedFlow()

    init {
        val token = TokenStore.token(context)
        _state.update {
            it.copy(
                hasToken = token != null,
                locked = token != null,
                tokenDialog = token == null,
                sort = TokenStore.sortMode(context),
                networksError = if (api == null) {
                    ApiErrors.message(ApiException(ApiException.Kind.BadUrl))
                } else {
                    null
                },
            )
        }
        if (token != null) loadNetworks()
    }

    fun unlock() = _state.update { it.copy(locked = false, lockMessage = null) }

    fun lock() {
        if (_state.value.hasToken) {
            _state.update { it.copy(locked = true, lockMessage = null) }
        }
    }

    /** No fingerprint and no screen lock at all: offer a way in. */
    fun lockUnavailable(message: String) =
        _state.update { it.copy(locked = true, lockMessage = message, lockCanBypass = true) }

    /** Authentication was attempted and failed; do not offer a bypass. */
    fun authenticationFailed(message: String) =
        _state.update { it.copy(locked = true, lockMessage = message, lockCanBypass = false) }

    fun loadNetworks() {
        val client = api ?: return
        val token = TokenStore.token(context)
        if (token == null) {
            _state.update { it.copy(tokenDialog = true, hasToken = false) }
            return
        }
        _state.update { it.copy(loadingNetworks = true, networksError = null) }
        viewModelScope.launch {
            val result = withContext(Dispatchers.IO) { runCatching { client.listNetworks(token) } }
            result.onSuccess { networks ->
                val sorted = networks.sortedWith(
                    compareBy({ it.displayName.lowercase() }, { it.id }),
                )
                _state.update {
                    it.copy(
                        loadingNetworks = false,
                        networks = sorted,
                        networksError = if (sorted.isEmpty()) {
                            "No networks — this token can't see any."
                        } else {
                            null
                        },
                    )
                }
                if (_state.value.selected == null) {
                    val wanted = TokenStore.lastNetwork(context)
                    sorted.firstOrNull { it.id == wanted }?.let(::openNetwork)
                }
            }.onFailure { error -> fail(error, loading = "networks") }
        }
    }

    fun openNetwork(network: Network) {
        val client = api ?: return
        val token = TokenStore.token(context) ?: return
        TokenStore.setLastNetwork(context, network.id)
        _state.update {
            it.copy(
                selected = network,
                loadingMembers = true,
                membersError = null,
                members = emptyList(),
                query = "",
            )
        }
        viewModelScope.launch {
            val result =
                withContext(Dispatchers.IO) { runCatching { client.listMembers(token, network.id) } }
            result.onSuccess { members ->
                _state.update { it.copy(loadingMembers = false, members = members) }
            }.onFailure { error -> fail(error, loading = "members") }
        }
    }

    fun setAuthorized(member: Member, authorized: Boolean) {
        val network = _state.value.selected ?: return
        val client = api ?: return
        val token = TokenStore.token(context) ?: return

        _state.update { it.copy(pendingNode = member.nodeId) }
        viewModelScope.launch {
            val result = withContext(Dispatchers.IO) {
                runCatching { client.setAuthorized(token, network.id, member.nodeId, authorized) }
            }
            _state.update { it.copy(pendingNode = null) }
            result.onSuccess { updated ->
                // The server's copy is authoritative.
                _state.update { current ->
                    current.copy(
                        members = current.members.map {
                            if (it.nodeId == updated.nodeId) updated else it
                        },
                    )
                }
                if (updated.authorized != authorized) {
                    _messages.emit("ZeroTier did not apply that change.")
                }
            }.onFailure { error ->
                if ((error as? ApiException)?.kind == ApiException.Kind.Unauthorized) {
                    _state.update { it.copy(banner = true) }
                } else if ((error as? ApiException)?.kind == ApiException.Kind.NotFound) {
                    _messages.emit("This member no longer exists.")
                    openNetwork(network)
                } else {
                    _messages.emit(messageFor(error))
                }
            }
        }
    }

    fun testToken(raw: String) {
        val client = api ?: return
        val token = raw.trim()
        if (token.length < 32 || token.any { it.isWhitespace() }) {
            _state.update {
                it.copy(
                    tokenTesting = false,
                    tokenValidated = false,
                    tokenMessage = "That does not look like a token: 32+ characters, no spaces.",
                    tokenMessageGood = false,
                )
            }
            return
        }

        _state.update {
            it.copy(
                tokenTesting = true,
                tokenValidated = false,
                tokenMessage = "Checking with ZeroTier…",
                tokenMessageGood = true,
            )
        }
        viewModelScope.launch {
            val result = withContext(Dispatchers.IO) { runCatching { client.validateToken(token) } }
            result.onSuccess { validation ->
                val who = validation.email?.let { " as $it" }.orEmpty()
                val networks =
                    if (validation.networks == 1) "1 network" else "${validation.networks} networks"
                _state.update {
                    it.copy(
                        tokenTesting = false,
                        tokenValidated = true,
                        tokenMessage = "Connected$who — $networks",
                        tokenMessageGood = true,
                    )
                }
            }.onFailure { error ->
                _state.update {
                    it.copy(
                        tokenTesting = false,
                        tokenValidated = false,
                        tokenMessage = messageFor(error),
                        tokenMessageGood = false,
                    )
                }
            }
        }
    }

    fun storeToken(raw: String) {
        if (!_state.value.tokenValidated) return
        TokenStore.storeToken(context, raw.trim())
        _state.update {
            it.copy(
                hasToken = true,
                tokenDialog = false,
                tokenValidated = false,
                tokenMessage = null,
                banner = false,
            )
        }
        loadNetworks()
    }

    fun showTokenDialog() {
        _state.update {
            it.copy(tokenDialog = true, tokenValidated = false, tokenMessage = null)
        }
    }

    fun dismissTokenDialog() {
        if (!_state.value.hasToken) return
        _state.update { it.copy(tokenDialog = false, tokenValidated = false, tokenMessage = null) }
    }

    fun removeToken() {
        TokenStore.clearToken(context)
        _state.update {
            it.copy(
                hasToken = false,
                tokenDialog = true,
                networks = emptyList(),
                selected = null,
                members = emptyList(),
                banner = false,
                tokenValidated = false,
                tokenMessage = null,
            )
        }
    }

    fun setSort(mode: SortMode) {
        TokenStore.setSortMode(context, mode)
        _state.update { it.copy(sort = mode) }
    }

    fun setQuery(query: String) = _state.update { it.copy(query = query) }

    fun setSearching(searching: Boolean) =
        _state.update { it.copy(searching = searching, query = if (searching) it.query else "") }

    fun copied(address: String) {
        _messages.tryEmit("Copied $address")
    }

    private fun fail(error: Throwable, loading: String) {
        val unauthorized = (error as? ApiException)?.kind == ApiException.Kind.Unauthorized
        _state.update {
            if (unauthorized) {
                it.copy(banner = true).withoutLoading(loading)
            } else {
                it.withError(loading, messageFor(error))
            }
        }
    }

    private fun UiState.withoutLoading(which: String): UiState =
        if (which == "networks") copy(loadingNetworks = false) else copy(loadingMembers = false)

    private fun UiState.withError(which: String, message: String): UiState =
        if (which == "networks") {
            copy(loadingNetworks = false, networksError = message)
        } else {
            copy(loadingMembers = false, membersError = message)
        }

    private fun messageFor(error: Throwable): String =
        if (error is ApiException) ApiErrors.message(error) else "Something went wrong."
}
