package mv.nis.zerotier.manager

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Lock
import androidx.compose.material.icons.filled.Menu
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Sort
import androidx.compose.material.icons.filled.Visibility
import androidx.compose.material.icons.filled.VisibilityOff
import androidx.compose.material.icons.outlined.ContentCopy
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DrawerValue
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalDrawerSheet
import androidx.compose.material3.ModalNavigationDrawer
import androidx.compose.material3.NavigationDrawerItem
import androidx.compose.material3.NavigationDrawerItemDefaults
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.rememberDrawerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlinx.coroutines.launch

private val SortMode.label: String
    get() = when (this) {
        SortMode.Name -> "Name"
        SortMode.Ip -> "IP address"
        SortMode.LastSeen -> "Last seen"
    }

@Composable
fun App(viewModel: MainViewModel, onQuit: () -> Unit, onRequestUnlock: () -> Unit) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val snackbar = remember { SnackbarHostState() }

    LaunchedEffect(viewModel) {
        viewModel.messages.collect { snackbar.showSnackbar(it) }
    }

    var showAbout by rememberSaveable { mutableStateOf(false) }
    if (showAbout) {
        AboutScreen(onDismiss = { showAbout = false })
        return
    }

    if (state.locked) {
        LockScreen(
            state = state,
            onUnlock = onRequestUnlock,
            onBypass = viewModel::unlock,
        )
        return
    }

    if (!state.hasToken || state.tokenDialog) {
        TokenScreen(
            state = state,
            onTest = viewModel::testToken,
            onStore = viewModel::storeToken,
            onDismiss = viewModel::dismissTokenDialog,
            onQuit = onQuit,
        )
        return
    }

    val drawerState = rememberDrawerState(DrawerValue.Closed)
    val scope = rememberCoroutineScope()

    ModalNavigationDrawer(
        drawerState = drawerState,
        drawerContent = {
            ModalDrawerSheet {
                Text(
                    "Networks",
                    style = MaterialTheme.typography.titleMedium,
                    modifier = Modifier.padding(start = 28.dp, top = 24.dp, bottom = 8.dp),
                )
                if (state.loadingNetworks) {
                    LinearProgressIndicator(Modifier.fillMaxWidth())
                }
                state.networksError?.let { message ->
                    Text(
                        message,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.error,
                        modifier = Modifier.padding(horizontal = 28.dp, vertical = 12.dp),
                    )
                }
                LazyColumn(Modifier.weight(1f)) {
                    items(state.networks, key = { it.id }) { network ->
                        NavigationDrawerItem(
                            label = {
                                Column {
                                    Text(network.displayName, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                    network.summary?.let {
                                        Text(
                                            it,
                                            style = MaterialTheme.typography.bodySmall,
                                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                                        )
                                    }
                                }
                            },
                            selected = state.selected?.id == network.id,
                            onClick = {
                                viewModel.openNetwork(network)
                                scope.launch { drawerState.close() }
                            },
                            modifier = Modifier.padding(NavigationDrawerItemDefaults.ItemPadding),
                        )
                    }
                }
                HorizontalDivider(Modifier.padding(vertical = 8.dp))
                NavigationDrawerItem(
                    label = { Text("Refresh networks") },
                    icon = { Icon(Icons.Filled.Refresh, null) },
                    selected = false,
                    onClick = {
                        viewModel.loadNetworks()
                        scope.launch { drawerState.close() }
                    },
                    modifier = Modifier.padding(NavigationDrawerItemDefaults.ItemPadding),
                )
                NavigationDrawerItem(
                    label = { Text("Replace token…") },
                    selected = false,
                    onClick = {
                        viewModel.showTokenDialog()
                        scope.launch { drawerState.close() }
                    },
                    modifier = Modifier.padding(NavigationDrawerItemDefaults.ItemPadding),
                )
                NavigationDrawerItem(
                    label = { Text("Remove token") },
                    selected = false,
                    onClick = {
                        viewModel.removeToken()
                        scope.launch { drawerState.close() }
                    },
                    modifier = Modifier.padding(NavigationDrawerItemDefaults.ItemPadding),
                )
                NavigationDrawerItem(
                    label = { Text("About") },
                    selected = false,
                    onClick = {
                        showAbout = true
                        scope.launch { drawerState.close() }
                    },
                    modifier = Modifier.padding(NavigationDrawerItemDefaults.ItemPadding),
                )
                Spacer(Modifier.height(16.dp))
            }
        },
    ) {
        Scaffold(
            topBar = {
                TopBar(
                    state = state,
                    onMenu = { scope.launch { drawerState.open() } },
                    onSort = viewModel::setSort,
                    onSearch = viewModel::setSearching,
                    onQuery = viewModel::setQuery,
                )
            },
            snackbarHost = { SnackbarHost(snackbar) },
        ) { padding ->
            Column(Modifier.padding(padding).fillMaxSize()) {
                if (state.banner) {
                    Surface(color = MaterialTheme.colorScheme.errorContainer) {
                        Row(
                            Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                "The token was rejected.",
                                style = MaterialTheme.typography.bodyMedium,
                                modifier = Modifier.weight(1f),
                            )
                            TextButton(onClick = viewModel::showTokenDialog) { Text("Fix") }
                        }
                    }
                }

                val selected = state.selected
                when {
                    selected == null -> Placeholder(
                        title = "Pick a network",
                        body = "Choose a network from the sidebar to see its members.",
                    )
                    state.loadingMembers -> Box(Modifier.fillMaxSize(), Alignment.Center) {
                        CircularProgressIndicator()
                    }
                    state.membersError != null -> Placeholder(
                        title = "Could not load members",
                        body = state.membersError.orEmpty(),
                        action = "Retry",
                        onAction = { viewModel.openNetwork(selected) },
                    )
                    else -> MemberList(
                        state = state,
                        onToggle = viewModel::setAuthorized,
                        onCopy = viewModel::copied,
                    )
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun TopBar(
    state: MainViewModel.UiState,
    onMenu: () -> Unit,
    onSort: (SortMode) -> Unit,
    onSearch: (Boolean) -> Unit,
    onQuery: (String) -> Unit,
) {
    Column {
        TopAppBar(
            title = { Text(state.selected?.displayName ?: "ZeroTier Manager") },
            navigationIcon = {
                IconButton(onClick = onMenu) {
                    Icon(Icons.Filled.Menu, contentDescription = "Networks")
                }
            },
            actions = {
                IconButton(onClick = { onSearch(!state.searching) }) {
                    Icon(Icons.Filled.Search, contentDescription = "Search members")
                }
                SortButton(state.sort, onSort)
            },
        )
        if (state.searching) {
            OutlinedTextField(
                value = state.query,
                onValueChange = onQuery,
                singleLine = true,
                placeholder = { Text("Search members") },
                modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp),
            )
        }
    }
}

@Composable
private fun SortButton(current: SortMode, onSort: (SortMode) -> Unit) {
    var open by remember { mutableStateOf(false) }
    Box {
        IconButton(onClick = { open = true }) {
            Icon(Icons.Filled.Sort, contentDescription = "Sort members")
        }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            SortMode.entries.forEach { mode ->
                DropdownMenuItem(
                    text = { Text(mode.label) },
                    leadingIcon = {
                        if (mode == current) {
                            Icon(Icons.Filled.Check, contentDescription = null)
                        }
                    },
                    onClick = {
                        onSort(mode)
                        open = false
                    },
                )
            }
        }
    }
}

@Composable
private fun MemberList(
    state: MainViewModel.UiState,
    onToggle: (Member, Boolean) -> Unit,
    onCopy: (String) -> Unit,
) {
    val members = remember(state.members, state.sort, state.query) {
        MemberSorting.apply(state.members, state.sort, state.query)
    }

    if (state.members.isEmpty()) {
        Placeholder(
            title = "No members yet",
            body = "A member appears here after its node first contacts the network controller.",
        )
        return
    }

    LazyColumn(Modifier.fillMaxSize()) {
        items(members, key = { it.nodeId }) { member ->
            MemberRow(
                member = member,
                pending = state.pendingNode == member.nodeId,
                onToggle = { checked -> onToggle(member, checked) },
                onCopy = onCopy,
            )
            HorizontalDivider()
        }
    }
}

@Composable
private fun MemberRow(
    member: Member,
    pending: Boolean,
    onToggle: (Boolean) -> Unit,
    onCopy: (String) -> Unit,
) {
    val context = LocalContext.current

    Row(
        Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(
                member.displayName,
                style = MaterialTheme.typography.titleSmall,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                metaLine(member),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (member.ipAssignments.isNotEmpty()) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    member.ipAssignments.forEach { address ->
                        Text(
                            address,
                            style = MaterialTheme.typography.bodySmall,
                            fontFamily = FontFamily.Monospace,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        IconButton(
                            onClick = {
                                val clipboard =
                                    context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                                clipboard.setPrimaryClip(ClipData.newPlainText("IP address", address))
                                onCopy(address)
                            },
                            modifier = Modifier.size(32.dp),
                        ) {
                            Icon(
                                Icons.Outlined.ContentCopy,
                                contentDescription = "Copy $address",
                                modifier = Modifier.size(16.dp),
                            )
                        }
                    }
                }
            }
        }

        if (pending) {
            CircularProgressIndicator(Modifier.size(20.dp))
        } else {
            Switch(
                checked = member.authorized == true,
                onCheckedChange = onToggle,
            )
        }
    }
}

private fun metaLine(member: Member): String {
    val parts = mutableListOf("node ${member.nodeId}")
    versionLabel(member.clientVersion).takeIf { it.isNotEmpty() }?.let(parts::add)
    member.lastSeenMillis?.let { parts.add("seen ${relativeTime(it)}") }
    return parts.joinToString(" · ")
}

@Composable
private fun Placeholder(
    title: String,
    body: String,
    action: String? = null,
    onAction: (() -> Unit)? = null,
) {
    Column(
        Modifier.fillMaxSize().padding(32.dp),
        verticalArrangement = Arrangement.Center,
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Text(title, style = MaterialTheme.typography.titleMedium)
        Spacer(Modifier.height(8.dp))
        Text(
            body,
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        if (action != null && onAction != null) {
            Spacer(Modifier.height(16.dp))
            Button(onClick = onAction) { Text(action) }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun AboutScreen(onDismiss: () -> Unit) {
    val uriHandler = LocalUriHandler.current

    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text("About ZeroTier Manager") },
                navigationIcon = {
                    IconButton(onClick = onDismiss) {
                        Icon(Icons.Filled.Close, contentDescription = "Close")
                    }
                },
            )
        },
    ) { padding ->
        Column(
            Modifier
                .padding(padding)
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(24.dp),
        ) {
            Text("ZeroTier Manager", style = MaterialTheme.typography.headlineSmall)
            Text(
                "Version ${BuildConfig.VERSION_NAME}",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Spacer(Modifier.height(16.dp))
            Text(
                "List your ZeroTier networks, list a network's members, and toggle one " +
                    "member's authorization.",
                style = MaterialTheme.typography.bodyMedium,
            )
            Spacer(Modifier.height(16.dp))
            Text(
                "Unofficial client. Not affiliated with, endorsed by, or sponsored by " +
                    "ZeroTier, Inc. ZeroTier and the ZeroTier logo are trademarks of ZeroTier, " +
                    "Inc. The launcher icon comes from the ZeroTier media kit and is used only " +
                    "to identify the service this client talks to.",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Spacer(Modifier.height(16.dp))
            Text(
                "Licensed under the GNU General Public License, version 3 or later. " +
                    "Source code is available under the same licence.",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Spacer(Modifier.height(8.dp))
            TextButton(
                onClick = { uriHandler.openUri("https://github.com/ibrahimhuycn/zerotier-manager") },
            ) { Text("Source code") }
            TextButton(
                onClick = { uriHandler.openUri("https://www.zerotier.com/media-kit/") },
            ) { Text("ZeroTier media kit") }
            TextButton(
                onClick = { uriHandler.openUri("https://www.gnu.org/licenses/gpl-3.0.html") },
            ) { Text("GPL-3.0 licence") }
        }
    }
}

@Composable
private fun LockScreen(
    state: MainViewModel.UiState,
    onUnlock: () -> Unit,
    onBypass: () -> Unit,
) {
    LaunchedEffect(Unit) { onUnlock() }

    Surface(Modifier.fillMaxSize()) {
        Column(
            Modifier.fillMaxSize().padding(32.dp),
            verticalArrangement = Arrangement.Center,
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Icon(
                Icons.Filled.Lock,
                contentDescription = null,
                modifier = Modifier.size(48.dp),
                tint = MaterialTheme.colorScheme.primary,
            )
            Spacer(Modifier.height(16.dp))
            Text("Locked", style = MaterialTheme.typography.headlineSmall)
            Spacer(Modifier.height(8.dp))
            Text(
                state.lockMessage
                    ?: "Unlock with your fingerprint or screen lock to manage members.",
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Spacer(Modifier.height(24.dp))
            Button(onClick = onUnlock) { Text("Unlock") }
            if (state.lockCanBypass) {
                Spacer(Modifier.height(8.dp))
                TextButton(onClick = onBypass) { Text("Continue without lock") }
            }
        }
    }
}

@Composable
private fun TokenScreen(
    state: MainViewModel.UiState,
    onTest: (String) -> Unit,
    onStore: (String) -> Unit,
    onDismiss: () -> Unit,
    onQuit: () -> Unit,
) {
    var text by rememberSaveable { mutableStateOf("") }
    var reveal by remember { mutableStateOf(false) }

    Surface(Modifier.fillMaxSize()) {
        Column(
            Modifier.fillMaxSize().padding(24.dp),
            verticalArrangement = Arrangement.Center,
        ) {
            Text("ZeroTier API token", style = MaterialTheme.typography.headlineSmall)
            Spacer(Modifier.height(8.dp))
            Text(
                "Paste a token from ZeroTier Central → Account → API tokens. " +
                    "It is kept in the Android Keystore, never in a file.",
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Spacer(Modifier.height(16.dp))
            OutlinedTextField(
                value = text,
                onValueChange = { text = it },
                singleLine = true,
                label = { Text("Token") },
                visualTransformation = if (reveal) {
                    VisualTransformation.None
                } else {
                    PasswordVisualTransformation()
                },
                trailingIcon = {
                    IconButton(onClick = { reveal = !reveal }) {
                        Icon(
                            if (reveal) Icons.Filled.VisibilityOff else Icons.Filled.Visibility,
                            contentDescription = if (reveal) "Hide token" else "Show token",
                        )
                    }
                },
                modifier = Modifier.fillMaxWidth(),
            )

            state.tokenMessage?.let { message ->
                Spacer(Modifier.height(12.dp))
                Text(
                    message,
                    style = MaterialTheme.typography.bodyMedium,
                    color = if (state.tokenMessageGood) {
                        MaterialTheme.colorScheme.primary
                    } else {
                        MaterialTheme.colorScheme.error
                    },
                )
            }

            Spacer(Modifier.height(20.dp))
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.End,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                TextButton(onClick = if (state.hasToken) onDismiss else onQuit) {
                    Text(if (state.hasToken) "Cancel" else "Quit")
                }
                Spacer(Modifier.width(8.dp))
                Button(onClick = { onTest(text) }, enabled = !state.tokenTesting) {
                    Text("Test token")
                }
                Spacer(Modifier.width(8.dp))
                Button(onClick = { onStore(text) }, enabled = state.tokenValidated) {
                    Text("Store")
                }
            }
        }
    }
}
