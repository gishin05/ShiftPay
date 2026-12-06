package com.shiftpay.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class AppUpdateManagerTest {
    @Test
    fun parseSemverParts_handlesPrefixesAndSuffixes() {
        assertEquals(listOf(0, 3, 2), AppUpdateManager.parseSemverParts("v0.3.2"))
        assertEquals(listOf(1, 2, 0), AppUpdateManager.parseSemverParts("V1.2.0-beta.1"))
        assertEquals(listOf(0, 3, 1), AppUpdateManager.parseSemverParts("0.3.1+build5"))
    }

    @Test
    fun isRemoteNewer_comparesSemanticVersions() {
        assertTrue(AppUpdateManager.isRemoteNewer("0.3.1", "v0.3.2"))
        assertTrue(AppUpdateManager.isRemoteNewer("0.3.2", "v0.4.0"))
        assertTrue(AppUpdateManager.isRemoteNewer("0.9.9", "v1.0.0"))
        assertFalse(AppUpdateManager.isRemoteNewer("0.3.2", "v0.3.2"))
        assertFalse(AppUpdateManager.isRemoteNewer("0.3.2", "v0.3.1"))
    }

    @Test
    fun selectBestApkAsset_prefersSupportedAbiAndFallsBackToUniversal() {
        val universal = ApkAssetCandidate("ShiftPay-v0.3.2-release.apk", "https://example.com/uni.apk", 4_800_000)
        val arm64 = ApkAssetCandidate("ShiftPay-v0.3.2-arm64-v8a.apk", "https://example.com/arm64.apk", 3_100_000)
        val sha = ApkAssetCandidate("ShiftPay-v0.3.2.apk.sha256", "https://example.com/sha256", 64)

        assertEquals(
            arm64,
            AppUpdateManager.selectBestApkAsset(listOf(sha, universal, arm64), listOf("arm64-v8a", "armeabi-v7a"))
        )
        assertEquals(
            universal,
            AppUpdateManager.selectBestApkAsset(listOf(sha, universal), listOf("arm64-v8a"))
        )
        assertNull(AppUpdateManager.selectBestApkAsset(listOf(sha), listOf("arm64-v8a")))
    }
}
