package id.ac.unimal.one.ui.components

import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import id.ac.unimal.one.R

/**
 * Dialog peringatan HTTP Portal (UI-HC-07). Wajib diakui sebelum login/Mode
 * Web di atas HTTP; tombol positif hanya "Saya memahami risikonya".
 */
@Composable
fun HttpWarningDialog(
    onAcknowledge: () -> Unit,
    onCancel: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onCancel,
        icon = {
            Icon(
                imageVector = Icons.Filled.Warning,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.tertiary,
            )
        },
        title = { Text(stringResource(R.string.http_warning_title)) },
        text = { Text(stringResource(R.string.http_warning_body)) },
        confirmButton = {
            TextButton(onClick = onAcknowledge) {
                Text(stringResource(R.string.http_warning_ack))
            }
        },
        dismissButton = {
            TextButton(onClick = onCancel) {
                Text(stringResource(R.string.action_cancel))
            }
        },
    )
}
