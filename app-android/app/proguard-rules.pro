# Unimal One — aturan R8/ProGuard (UI: JNA + UniFFI wajib dipertahankan)
# Binding Kotlin UniFFI 0.32.2 dan JNA jangan di-obfuscate/dihapus.

-keep class com.sun.jna.** { *; }
-keep interface com.sun.jna.** { *; }
-keep class uniffi.** { *; }
-keepnames class uniffi.** { *; }
-dontwarn com.sun.jna.**
-dontwarn uniffi.**

# kotlinx.serialization: pertahankan serializer hasil generate untuk DTO UI.
-keepattributes Signature, InnerClasses, EnclosingMethod
-keep,includedescriptorclasses class id.ac.unimal.one.core.**$$serializer { *; }
-keepclassmembers class id.ac.unimal.one.core.** {
    *** Companion;
    *** serializer(...);
}
-keepclasseswithmembernames class * {
    @kotlinx.serialization.Serializable <fields>;
}
-dontwarn kotlinx.serialization.**
