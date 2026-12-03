package mv.nis.zerotier.manager

import okhttp3.HttpUrl
import okhttp3.HttpUrl.Companion.toHttpUrl
import okhttp3.HttpUrl.Companion.toHttpUrlOrNull
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import org.json.JSONArray
import org.json.JSONObject
import java.io.IOException
import java.util.concurrent.TimeUnit

class ApiException(val kind: Kind, val code: Int? = null) : Exception(kind.name) {
    enum class Kind { Unauthorized, Forbidden, NotFound, RateLimited, Server, Network, BadUrl }
}

data class Validation(val email: String?, val networks: Int)

object ApiErrors {
    fun message(error: ApiException): String = when (error.kind) {
        ApiException.Kind.Unauthorized -> "The token was rejected. Replace it to continue."
        ApiException.Kind.Forbidden ->
            "This token can't authorize members on this network (needs the authorize permission)."
        ApiException.Kind.NotFound -> "This member no longer exists."
        ApiException.Kind.RateLimited -> "Rate limited by ZeroTier — try again in a moment."
        ApiException.Kind.Server -> "ZeroTier returned an error (${error.code})."
        ApiException.Kind.Network -> "No connection to ZeroTier."
        ApiException.Kind.BadUrl -> "Invalid API base URL."
    }
}

/**
 * Same rules as the desktop client: TLS everywhere except loopback and the
 * emulator's host alias 10.0.2.2, which the mock API needs.
 */
class ApiClient(rawBaseUrl: String = BuildConfig.API_BASE_URL) {
    private val http = OkHttpClient.Builder()
        .callTimeout(15, TimeUnit.SECONDS)
        .build()

    private val base: String = normalize(rawBaseUrl)

    fun validateToken(token: String): Validation {
        // GET /status answers 200 even for a rejected token, so it proves nothing.
        val networks = listNetworks(token)
        val email = runCatching { status(token) }.getOrNull()
        return Validation(email = email, networks = networks.size)
    }

    fun listNetworks(token: String): List<Network> =
        JSONArray(execute(authorized(token, "network"))).objects().map { json ->
            val config = json.optJSONObject("config")
            Network(
                id = json.optString("id"),
                name = config?.optStringOrNull("name"),
                authorizedCount = json.optIntOrNull("authorizedMemberCount"),
                totalCount = json.optIntOrNull("totalMemberCount"),
            )
        }

    fun listMembers(token: String, networkId: String): List<Member> =
        JSONArray(execute(authorized(token, "network/$networkId/member"))).objects().map(::parseMember)

    fun setAuthorized(token: String, networkId: String, nodeId: String, authorized: Boolean): Member {
        val body = JSONObject()
            .put("config", JSONObject().put("authorized", authorized))
            .toString()
            .toRequestBody(JSON)
        val request = Request.Builder()
            .url(url("network/$networkId/member/$nodeId"))
            .header("Authorization", "token $token")
            .post(body)
            .build()
        return parseMember(JSONObject(execute(request)))
    }

    private fun status(token: String): String? {
        val json = JSONObject(execute(authorized(token, "status")))
        return json.optJSONObject("user")?.optStringOrNull("email")
    }

    private fun parseMember(json: JSONObject): Member {
        val config = json.optJSONObject("config")
        val ips = config?.optJSONArray("ipAssignments")?.let { array ->
            (0 until array.length()).mapNotNull { index ->
                array.optString(index).takeIf { it.isNotBlank() }
            }
        }.orEmpty()
        return Member(
            nodeId = json.optString("nodeId"),
            name = json.optStringOrNull("name"),
            authorized = config?.optBooleanOrNull("authorized"),
            ipAssignments = ips,
            lastSeen = json.optLongOrNull("lastSeen"),
            clientVersion = json.optStringOrNull("clientVersion"),
        )
    }

    private fun authorized(token: String, path: String): Request =
        Request.Builder()
            .url(url(path))
            .header("Authorization", "token $token")
            .get()
            .build()

    private fun url(path: String): HttpUrl =
        base.toHttpUrl().newBuilder().addPathSegments(path).build()

    private fun execute(request: Request): String {
        try {
            http.newCall(request).execute().use { response ->
                val body = response.body?.string().orEmpty()
                if (response.isSuccessful) return body
                throw when (response.code) {
                    401 -> ApiException(ApiException.Kind.Unauthorized, 401)
                    403 -> ApiException(ApiException.Kind.Forbidden, 403)
                    404 -> ApiException(ApiException.Kind.NotFound, 404)
                    429 -> ApiException(ApiException.Kind.RateLimited, 429)
                    else -> ApiException(ApiException.Kind.Server, response.code)
                }
            }
        } catch (error: IOException) {
            throw ApiException(ApiException.Kind.Network)
        }
    }

    private fun normalize(raw: String): String {
        val trimmed = raw.trim()
        val url = trimmed.toHttpUrlOrNull()
            ?: throw ApiException(ApiException.Kind.BadUrl)
        val loopback = url.host in setOf("127.0.0.1", "::1", "localhost", "10.0.2.2")
        val allowed = url.scheme == "https" || (url.scheme == "http" && loopback)
        if (!allowed) throw ApiException(ApiException.Kind.BadUrl)
        return if (trimmed.endsWith("/")) trimmed else "$trimmed/"
    }

    private companion object {
        val JSON = "application/json; charset=utf-8".toMediaType()
    }
}

private fun JSONArray.objects(): List<JSONObject> =
    (0 until length()).mapNotNull { index -> optJSONObject(index) }

private fun JSONObject.optStringOrNull(key: String): String? {
    if (!has(key) || isNull(key)) return null
    val value = optString(key)
    return value.takeIf { it.isNotBlank() }
}

private fun JSONObject.optIntOrNull(key: String): Int? =
    if (!has(key) || isNull(key)) null else optInt(key)

private fun JSONObject.optLongOrNull(key: String): Long? =
    if (!has(key) || isNull(key)) null else optLong(key)

private fun JSONObject.optBooleanOrNull(key: String): Boolean? =
    if (!has(key) || isNull(key)) null else optBoolean(key)
