package id.ac.unimal.one.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import id.ac.unimal.one.R

/**
 * Grup 1 — Onboarding 3 slide jujur (BAB 6.1):
 * (1) tidak resmi, (2) peringatan HTTP Portal, (3) pilihan sync RAMA awal.
 * [onFinish] menerima mode FFI ("quick_recent"|"full"|null) + Published Only.
 */
@Composable
fun OnboardingScreen(
    onFinish: (syncMode: String?, publishedOnly: Boolean) -> Unit,
) {
    var page by remember { mutableIntStateOf(0) }
    var syncChoice by remember { mutableStateOf("quick_recent") }
    var publishedOnly by remember { mutableStateOf(true) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(24.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Spacer(modifier = Modifier.height(48.dp))
        Text(
            text = stringResource(R.string.app_name),
            style = MaterialTheme.typography.headlineMedium,
            color = MaterialTheme.colorScheme.primary,
        )
        Text(
            text = stringResource(R.string.app_tagline),
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            textAlign = TextAlign.Center,
        )
        Spacer(modifier = Modifier.height(32.dp))

        when (page) {
            0 -> OnboardingPage(
                titleRes = R.string.onboarding_1_title,
                bodyRes = R.string.onboarding_1_body,
            )
            1 -> OnboardingPage(
                titleRes = R.string.onboarding_2_title,
                bodyRes = R.string.onboarding_2_body,
            )
            else -> {
                Text(
                    text = stringResource(R.string.onboarding_3_title),
                    style = MaterialTheme.typography.titleLarge,
                    textAlign = TextAlign.Center,
                )
                Spacer(modifier = Modifier.height(12.dp))
                Text(
                    text = stringResource(R.string.onboarding_3_body),
                    style = MaterialTheme.typography.bodyMedium,
                    textAlign = TextAlign.Center,
                )
                Spacer(modifier = Modifier.height(24.dp))
                SyncChoiceRow(
                    labelRes = R.string.sync_quick,
                    selected = syncChoice == "quick_recent",
                    onSelect = { syncChoice = "quick_recent" },
                )
                SyncChoiceRow(
                    labelRes = R.string.sync_full,
                    selected = syncChoice == "full",
                    onSelect = { syncChoice = "full" },
                )
                SyncChoiceRow(
                    labelRes = R.string.sync_later,
                    selected = syncChoice == "later",
                    onSelect = { syncChoice = "later" },
                )
                Spacer(modifier = Modifier.height(16.dp))
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = stringResource(R.string.published_only_default),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    Switch(checked = publishedOnly, onCheckedChange = { publishedOnly = it })
                }
            }
        }

        Spacer(modifier = Modifier.weight(1f))

        // Indikator halaman
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            for (i in 0..2) {
                val color = if (i == page) {
                    MaterialTheme.colorScheme.primary
                } else {
                    MaterialTheme.colorScheme.surfaceContainerHigh
                }
                Box(
                    modifier = Modifier
                        .size(10.dp)
                        .clip(CircleShape)
                        .background(color),
                )
            }
        }
        Spacer(modifier = Modifier.height(16.dp))

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            TextButton(onClick = { onFinish(null, publishedOnly) }) {
                Text(stringResource(R.string.onboarding_skip))
            }
            if (page > 0) {
                TextButton(onClick = { page -= 1 }) {
                    Text(stringResource(R.string.action_back))
                }
            }
            Button(
                onClick = {
                    if (page < 2) {
                        page += 1
                    } else {
                        onFinish(
                            syncMode = if (syncChoice == "later") null else syncChoice,
                            publishedOnly = publishedOnly,
                        )
                    }
                },
            ) {
                Text(
                    stringResource(
                        if (page < 2) R.string.action_next else R.string.action_finish,
                    ),
                )
            }
        }
    }
}

@Composable
private fun OnboardingPage(titleRes: Int, bodyRes: Int) {
    Column(horizontalAlignment = Alignment.CenterHorizontally) {
        Text(
            text = stringResource(titleRes),
            style = MaterialTheme.typography.titleLarge,
            textAlign = TextAlign.Center,
        )
        Spacer(modifier = Modifier.height(12.dp))
        Text(
            text = stringResource(bodyRes),
            style = MaterialTheme.typography.bodyMedium,
            textAlign = TextAlign.Center,
        )
    }
}

@Composable
private fun SyncChoiceRow(labelRes: Int, selected: Boolean, onSelect: () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .selectable(selected = selected, onClick = onSelect)
            .padding(vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = selected, onClick = onSelect)
        Text(
            text = stringResource(labelRes),
            style = MaterialTheme.typography.bodyLarge,
            modifier = Modifier.padding(start = 12.dp),
        )
    }
}
