import java.io.File

plugins {
    alias(libs.plugins.android.application)
    // AGP 9.x: Kotlin built-in — plugin org.jetbrains.kotlin.android ditolak
    // saat apply (pesan AGP: tidak lagi diperlukan sejak AGP 9.0).
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.kotlin.serialization)
}

// Signing release hanya bila CI menyediakan keystore (lihat ci-android-arm64.yml:
// env RELEASE_STORE_FILE/RELEASE_STORE_PASSWORD/RELEASE_KEY_ALIAS/RELEASE_KEY_PASSWORD).
val releaseStoreFile: File? = System.getenv("RELEASE_STORE_FILE")?.let { File(it) }
val hasReleaseSigning = releaseStoreFile?.exists() == true

android {
    namespace = "id.ac.unimal.one"
    // compileSdk 37: dependensi AndroidX 2026 (Material3 1.5.0 dkk.) mewajibkan
    // compile terhadap API 37; targetSdk tetap 36 (perilaku runtime tidak berubah).
    compileSdk = 37

    defaultConfig {
        applicationId = "id.ac.unimal.one"
        minSdk = 26
        targetSdk = 36
        versionCode = 3
        versionName = "1.1.1"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"

        // UI-HC-04: arm64-v8a ONLY (16 KB alignment diverifikasi CI via readelf).
        ndk {
            abiFilters += "arm64-v8a"
        }
    }

    signingConfigs {
        if (hasReleaseSigning) {
            create("release") {
                storeFile = releaseStoreFile
                storePassword = System.getenv("RELEASE_STORE_PASSWORD")
                keyAlias = System.getenv("RELEASE_KEY_ALIAS")
                keyPassword = System.getenv("RELEASE_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
            if (hasReleaseSigning) {
                signingConfig = signingConfigs.getByName("release")
            }
        }
        debug {
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    buildFeatures {
        compose = true
        buildConfig = true
    }

    packaging {
        jniLibs {
            // UI-HC-04: modern packaging (16 KB page size friendly).
            useLegacyPackaging = false
        }
    }

    lint {
        abortOnError = false
        checkReleaseBuilds = false
    }
}

dependencies {
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.lifecycle.runtime.ktx)
    implementation(libs.androidx.lifecycle.viewmodel.compose)
    implementation(libs.androidx.navigation.compose)
    implementation(libs.androidx.work.runtime.ktx)
    implementation(libs.androidx.biometric)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.compose.material.icons)
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.graphics)
    implementation(libs.androidx.compose.foundation)
    implementation(libs.kotlinx.coroutines.android)
    implementation(libs.kotlinx.serialization.json)
    // UniFFI 0.32.2 Kotlin bindings memerlukan JNA @aar >= 5.14.0
    // (docs/contracts/uniffi-contract.md). Notasi @aar wajib di luar katalog versi.
    implementation("net.java.dev.jna:jna:${libs.versions.jna.get()}@aar")

    testImplementation(libs.junit)
    debugImplementation(libs.androidx.compose.ui.tooling)
}
