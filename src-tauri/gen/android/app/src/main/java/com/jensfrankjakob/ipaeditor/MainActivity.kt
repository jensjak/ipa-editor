package com.jensfrankjakob.ipaeditor

import android.graphics.Color
import android.os.Bundle
import android.view.View
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    // Helle Symbole in Status- und Navigationsleiste: dahinter liegt immer
    // die dunkle Kopfzeilenfarbe (windowBackground im Theme).
    enableEdgeToEdge(
      statusBarStyle = SystemBarStyle.dark(Color.TRANSPARENT),
      navigationBarStyle = SystemBarStyle.dark(Color.TRANSPARENT)
    )
    super.onCreate(savedInstanceState)

    // Die Webansicht bekommt genau die freie Fläche: ohne Systemleisten,
    // Kameraausschnitt und Bildschirmtastatur. So bleibt die Schnellzeile der
    // Palette über der Tastatur sichtbar, auch bei erzwungenem Edge-to-Edge
    // (Android 15 und neuer).
    val content = findViewById<View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
      val free = insets.getInsets(
        WindowInsetsCompat.Type.systemBars() or
          WindowInsetsCompat.Type.displayCutout() or
          WindowInsetsCompat.Type.ime()
      )
      view.setPadding(free.left, free.top, free.right, free.bottom)
      WindowInsetsCompat.CONSUMED
    }
  }
}
