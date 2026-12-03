package com.music.bitchord.data

import org.junit.Assert.assertEquals
import org.junit.Test

class UpdateReleaseAssetsTest {
    private val assets = listOf(
        UpdateReleaseAsset("Melora-1.10.0-android-arm64-v8a.apk", "arm64", true),
        UpdateReleaseAsset("Melora-1.10.0-android-x86_64.apk", "x86", true),
        UpdateReleaseAsset("Melora-1.10.0-android-universal.apk", "universal", true),
        UpdateReleaseAsset("MeloraTV-1.10.0-android-arm64-v8a.apk", "tv", true),
        UpdateReleaseAsset("Melora-1.10.0-android-armeabi-v7a.apk", "pending", false),
    )

    @Test
    fun selectsDeviceAbiBeforeUniversal() {
        assertEquals("arm64", selectUpdateApkAsset(assets, "Melora-", listOf("arm64-v8a")))
    }

    @Test
    fun fallsBackToUniversalWhenDeviceAbiIsMissing() {
        assertEquals("universal", selectUpdateApkAsset(assets, "Melora-", listOf("x86")))
    }

    @Test
    fun rejectsOtherProductsAndUnuploadedAssets() {
        // The only eligible match is the universal APK; TV and pending assets are ignored.
        assertEquals("universal", selectUpdateApkAsset(assets, "Melora-", listOf("armeabi-v7a")))
    }

    @Test
    fun acceptsLegacyUnderscoreAbiSuffix() {
        val legacy = listOf(UpdateReleaseAsset("Melora-1.9_arm64-v8a.apk", "legacy", true))
        assertEquals("legacy", selectUpdateApkAsset(legacy, "Melora-", listOf("arm64-v8a")))
    }
}
