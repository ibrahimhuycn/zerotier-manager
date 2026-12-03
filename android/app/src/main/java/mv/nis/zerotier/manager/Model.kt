package mv.nis.zerotier.manager

import java.net.InetAddress

data class Network(
    val id: String,
    val name: String?,
    val authorizedCount: Int?,
    val totalCount: Int?,
) {
    val displayName: String
        get() = name?.takeIf { it.isNotBlank() } ?: id

    val summary: String?
        get() = when {
            authorizedCount != null && totalCount != null -> "$authorizedCount of $totalCount authorized"
            totalCount != null -> "$totalCount members"
            else -> null
        }
}

data class Member(
    val nodeId: String,
    val name: String?,
    val authorized: Boolean?,
    val ipAssignments: List<String>,
    val lastSeen: Long?,
    val clientVersion: String?,
) {
    val displayName: String
        get() = name?.takeIf { it.isNotBlank() } ?: nodeId.ifBlank { "Unnamed member" }

    /** Zero and absent both mean "never seen". */
    val lastSeenMillis: Long?
        get() = lastSeen?.takeIf { it > 0 }
}

enum class SortMode { Name, Ip, LastSeen }

/**
 * Authorization is deliberately not a sort key: sorting by it made rows jump
 * away from the switch that had just been tapped.
 */
object MemberSorting {
    fun apply(members: List<Member>, mode: SortMode, query: String): List<Member> {
        val needle = query.trim().lowercase()
        val filtered = if (needle.isEmpty()) {
            members
        } else {
            members.filter {
                it.displayName.lowercase().contains(needle) || it.nodeId.lowercase().contains(needle)
            }
        }
        return filtered.sortedWith(comparator(mode))
    }

    fun comparator(mode: SortMode): Comparator<Member> = Comparator { a, b ->
        when (mode) {
            SortMode.Name -> byName(a, b)
            SortMode.Ip -> {
                val left = firstAddress(a)
                val right = firstAddress(b)
                when {
                    left != null && right != null ->
                        compareAddresses(left, right).takeIf { it != 0 } ?: byName(a, b)
                    left != null -> -1
                    right != null -> 1
                    else -> byName(a, b)
                }
            }
            SortMode.LastSeen -> {
                val seen = (b.lastSeenMillis ?: 0).compareTo(a.lastSeenMillis ?: 0)
                if (seen != 0) seen else byName(a, b)
            }
        }
    }

    private fun byName(a: Member, b: Member): Int {
        val byName = a.displayName.lowercase().compareTo(b.displayName.lowercase())
        return if (byName != 0) byName else a.nodeId.compareTo(b.nodeId)
    }

    private fun firstAddress(member: Member): ByteArray? =
        member.ipAssignments.firstOrNull()?.let { candidate ->
            runCatching { InetAddress.getByName(candidate).address }.getOrNull()
        }

    private fun compareAddresses(a: ByteArray, b: ByteArray): Int {
        if (a.size != b.size) return a.size - b.size // IPv4 before IPv6
        for (index in a.indices) {
            val difference = (a[index].toInt() and 0xff) - (b[index].toInt() and 0xff)
            if (difference != 0) return difference
        }
        return 0
    }
}

/**
 * Central already sends `clientVersion` as `v1.16.2`; add a `v` only when it is
 * missing, so the row never reads `vv1.16.2`.
 */
fun versionLabel(raw: String?): String {
    val trimmed = raw?.trim().orEmpty()
    if (trimmed.isEmpty()) return ""
    return if (trimmed.startsWith("v", ignoreCase = true)) trimmed else "v$trimmed"
}

fun relativeTime(millis: Long): String {
    val seconds = ((System.currentTimeMillis() - millis).coerceAtLeast(0)) / 1000
    return when {
        seconds < 60 -> "just now"
        seconds < 3600 -> "${seconds / 60}m ago"
        seconds < 86_400 -> "${seconds / 3600}h ago"
        else -> "${seconds / 86_400}d ago"
    }
}
