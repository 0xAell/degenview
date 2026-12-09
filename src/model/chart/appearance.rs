use crate::model::{ChartCanvas, ChartStyle, PriceFormat, SmallPrices};
use serde::{Deserialize, Serialize};

/// Per-chart colors, price-axis precision, chart type and canvas. New charts use
/// the Hyperliquid-inspired seafoam teal (`#2EB29A`) and dusty rose (`#DB667A`) candle palette.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(from = "StoredAppearance")]
pub struct ChartAppearance {
    pub bullish: [u8; 3],
    pub bearish: [u8; 3],
    /// None chooses precision from the price magnitude; Some(0..=12) fixes the axis precision.
    pub axis_decimals: Option<u8>,
    /// How a price under 0.001 reads: its zeros counted (`0.0₅278`) or written out.
    pub axis_small_prices: SmallPrices,
    /// How the bars are drawn, and each chart type's own settings; old rows read as candles.
    pub style: ChartStyle,
    /// The chart's background, grid, crosshair, watermark, scales, buttons and margins; old rows
    /// read as the default canvas.
    pub canvas: ChartCanvas,
}

impl Default for ChartAppearance {
    fn default() -> Self {
        Self {
            bullish: Self::DEFAULT_BULLISH,
            bearish: Self::DEFAULT_BEARISH,
            axis_decimals: None,
            axis_small_prices: SmallPrices::default(),
            style: ChartStyle::default(),
            canvas: ChartCanvas::default(),
        }
    }
}

impl ChartAppearance {
    pub(crate) const DEFAULT_BULLISH: [u8; 3] = [46, 178, 154];
    pub(crate) const DEFAULT_BEARISH: [u8; 3] = [219, 102, 122];

    /// How this chart prints a price on its axis, crosshair, readouts and drawings.
    pub fn price_format(&self) -> PriceFormat {
        PriceFormat {
            decimals: self.axis_decimals,
            small: self.axis_small_prices,
            // The market's, not the chart's: the card sets it where it knows the market.
            in_units: false,
        }
    }
}

#[derive(Deserialize)]
#[serde(default, rename = "ChartAppearance")]
struct StoredAppearance {
    bullish: [u8; 3],
    bearish: [u8; 3],
    axis_decimals: Option<u8>,
    axis_small_prices: SmallPrices,
    style: ChartStyle,
    canvas: ChartCanvas,
}

impl Default for StoredAppearance {
    fn default() -> Self {
        let defaults = ChartAppearance::default();
        Self {
            bullish: defaults.bullish,
            bearish: defaults.bearish,
            axis_decimals: defaults.axis_decimals,
            axis_small_prices: defaults.axis_small_prices,
            style: defaults.style,
            canvas: defaults.canvas,
        }
    }
}

impl From<StoredAppearance> for ChartAppearance {
    fn from(stored: StoredAppearance) -> Self {
        // Upstream and earlier builds saved their default candle pairs verbatim. Refresh those
        // exact factory pairs and leave any customized side or per-series override intact.
        let (bullish, bearish) = match (stored.bullish, stored.bearish) {
            ([8, 153, 129], [242, 54, 69]) | ([38, 166, 154], [239, 83, 80]) => {
                (Self::DEFAULT_BULLISH, Self::DEFAULT_BEARISH)
            }
            colors => colors,
        };
        Self {
            bullish,
            bearish,
            axis_decimals: stored.axis_decimals,
            axis_small_prices: stored.axis_small_prices,
            style: stored.style,
            canvas: stored.canvas,
        }
    }
}
