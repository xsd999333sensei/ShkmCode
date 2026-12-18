package com.shkmcode.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import com.shkmcode.app.ui.ShkmRoot
import com.shkmcode.app.ui.theme.ShkmTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            ShkmTheme {
                ShkmRoot()
            }
        }
    }
}
