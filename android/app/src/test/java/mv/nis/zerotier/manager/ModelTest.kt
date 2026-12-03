package mv.nis.zerotier.manager

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Test

class ModelTest {

    private fun member(
        name: String,
        node: String,
        authorized: Boolean,
        ips: List<String> = emptyList(),
        seen: Long = 0,
    ) = Member(
        nodeId = node,
        name = name,
        authorized = authorized,
        ipAssignments = ips,
        lastSeen = seen,
        clientVersion = null,
    )

    @Test
    fun versionIsNeverDoublePrefixed() {
        assertEquals("v1.16.2", versionLabel("v1.16.2"))
        assertEquals("V1.16.2", versionLabel("V1.16.2"))
        assertEquals("v1.16.2", versionLabel("1.16.2"))
        assertEquals("v1.16.2", versionLabel("  1.16.2 "))
        assertEquals("", versionLabel(""))
        assertEquals("", versionLabel(null))
    }

    @Test
    fun nameSortIsCaseInsensitive() {
        val first = member("alpha", "0000000001", false)
        val second = member("Beta", "0000000002", false)
        assertEquals(-1, MemberSorting.comparator(SortMode.Name).compare(first, second))
    }

    /** Toggling authorization must not move a row. */
    @Test
    fun authorizingDoesNotChangeOrder() {
        val before = member("laptop", "abcdef0123", false, listOf("10.0.0.2"))
        val after = member("laptop", "abcdef0123", true, listOf("10.0.0.2"))
        val other = member("nas", "abcdef0124", true, listOf("10.0.0.3"))
        val comparator = MemberSorting.comparator(SortMode.Name)

        assertEquals(
            Integer.signum(comparator.compare(before, other)),
            Integer.signum(comparator.compare(after, other)),
        )
        assertEquals(
            Integer.signum(comparator.compare(other, before)),
            Integer.signum(comparator.compare(other, after)),
        )
        assertNotEquals(0, comparator.compare(before, other))
    }

    @Test
    fun ipSortIsNumericAndPutsMissingLast() {
        val ten = member("b", "0000000002", false, listOf("10.0.0.2"))
        val nine = member("a", "0000000001", false, listOf("9.0.0.9"))
        val none = member("c", "0000000003", false)
        val comparator = MemberSorting.comparator(SortMode.Ip)

        assertEquals(-1, Integer.signum(comparator.compare(nine, ten)))
        assertEquals(-1, Integer.signum(comparator.compare(ten, none)))
        assertEquals(1, Integer.signum(comparator.compare(none, ten)))
    }

    @Test
    fun lastSeenSortIsNewestFirst() {
        val newest = member("new", "0000000001", false, seen = 2_000)
        val oldest = member("old", "0000000002", false, seen = 1_000)
        assertEquals(
            -1,
            Integer.signum(MemberSorting.comparator(SortMode.LastSeen).compare(newest, oldest)),
        )
    }
}
