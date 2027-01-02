//! Queries that depend only on a printed ability or counter values.
use crate::capacity::CapacityExt;
use crate::cards::*;
use crate::engine::Zone;

impl ActivatedAbility {
    pub fn source_zone(&self) -> Zone {
        match self.origin {
            ActivationOrigin::Battlefield
            | ActivationOrigin::BattlefieldBottomLibrary
            | ActivationOrigin::BattlefieldAnyPlayer
            | ActivationOrigin::OpponentBattlefieldAsSorcery => Zone::Battlefield,
            ActivationOrigin::Hand => Zone::Hand,
            ActivationOrigin::Exile => Zone::Exile,
            ActivationOrigin::Emblem => Zone::Command,
            ActivationOrigin::Graveyard | ActivationOrigin::GraveyardBottomLibrary => {
                Zone::Graveyard
            }
        }
    }

    pub fn x_symbols(&self) -> u32 {
        if matches!(
            self.program.first(),
            Some(
                Instruction::WaterbendXCost { .. }
                    | Instruction::ActivationXFromLinkedExileManaValue
            )
        ) {
            return 1;
        }
        if self.source_counter_uses_mana_x() {
            return 1;
        }
        if let Some(Instruction::ActivationXWithMinimum { symbols, .. }) = self.program.first() {
            return u32::from(*symbols);
        }
        u32::try_from(
            self.program
                .iter()
                .take_while(|i| **i == Instruction::ActivationX)
                .count(),
        )
        .capacity("activation X header count")
    }
    pub fn minimum_x(&self) -> u32 {
        match self.program.first() {
            Some(Instruction::ActivationXWithMinimum { minimum, .. }) => *minimum,
            Some(Instruction::WaterbendXCost { minimum }) => *minimum,
            _ => 0,
        }
    }
    pub fn has_x_cost(&self) -> bool {
        self.x_symbols() != 0 || self.life_x_cost() || self.nonmana_x()
    }
    pub fn nonmana_x(&self) -> bool {
        self.quantity_x_cost() || self.program.first() == Some(&Instruction::ActivationNonmanaX)
    }
    /// Quantities can use the scalar funding search. Several counters can
    /// come from one object, so only distinct-object costs have a board cap.
    pub fn quantity_x_cost(&self) -> bool {
        self.counted_object_x_cost()
            || self.cost.additional.is_some_and(|spec| {
                matches!(
                    spec.kind,
                    EffectChoiceKind::RemoveChosenXPermanentCounters { amount: None, .. }
                )
            })
    }
    pub fn counted_object_x_cost(&self) -> bool {
        self.cost.additional.is_some_and(|spec| {
            matches!(
                spec.kind,
                EffectChoiceKind::TapXPermanents
                    | EffectChoiceKind::SacrificeXPermanents
                    | EffectChoiceKind::DiscardXCards(None)
                    | EffectChoiceKind::ExileGraveyardLinkedPositiveX(None)
                    | EffectChoiceKind::ExileXGraveyardCards
            )
        })
    }

    pub fn crew_minimum(&self) -> Option<u16> {
        match self.program {
            [Instruction::Crew { minimum }] => Some(*minimum),
            _ => None,
        }
    }

    pub fn saddle_minimum(&self) -> Option<u16> {
        match self.program {
            [Instruction::BecomeSaddled { minimum }] => Some(*minimum),
            _ => None,
        }
    }

    /// Count the remaining counters after reserving separate declared costs.
    pub fn all_source_counter_payment(
        &self,
        payment: &Counters,
        available: CounterAmounts<'_>,
    ) -> Option<(CounterKind, u64)> {
        let kind = self.all_source_counter_cost()?;
        let loyalty = if kind == CounterKind::Loyalty {
            self.cost
                .loyalty
                .filter(|change| *change < 0)
                .map_or(0, |change| u64::from(change.unsigned_abs()))
        } else {
            0
        };
        let amount = available
            .get(kind)
            .saturating_sub(payment.get(kind))
            .saturating_sub(loyalty);
        Some((kind, amount))
    }

    pub fn loyalty_target_value_base(&self) -> Option<TargetRule> {
        let spec = self.targets.single()?;
        if self.cost.loyalty == Some(0)
            && self.source_counter_cost() == Some(CounterKind::Loyalty)
            && spec.min == 1
            && spec.max == 1
            && let TargetRule::ManaValueExactly {
                base,
                amount: AmountValue::ChosenX,
                ..
            } = spec.rule
        {
            Some(*base)
        } else {
            None
        }
    }
}

#[doc(hidden)]
impl CounterKind {
    pub const KEYWORDS: [Self; 13] = [
        Self::Haste,
        Self::Flying,
        Self::FirstStrike,
        Self::DoubleStrike,
        Self::Deathtouch,
        Self::Indestructible,
        Self::Lifelink,
        Self::Menace,
        Self::Reach,
        Self::Trample,
        Self::Vigilance,
        Self::Hexproof,
        Self::Decayed,
    ];
    pub fn keyword(self) -> Option<Keywords> {
        Some(match self {
            Self::Haste => Keywords::HASTE,
            Self::Flying => Keywords::FLYING,
            Self::FirstStrike => Keywords::FIRST_STRIKE,
            Self::DoubleStrike => Keywords::DOUBLE_STRIKE,
            Self::Deathtouch => Keywords::DEATHTOUCH,
            Self::Indestructible => Keywords::INDESTRUCTIBLE,
            Self::Lifelink => Keywords::LIFELINK,
            Self::Menace => Keywords::MENACE,
            Self::Reach => Keywords::REACH,
            Self::Trample => Keywords::TRAMPLE,
            Self::Vigilance => Keywords::VIGILANCE,
            Self::Hexproof => Keywords::HEXPROOF,
            Self::Decayed => Keywords::DECAYED,
            _ => return None,
        })
    }
}

impl CounterAmounts<'_> {
    pub fn keyword_amounts(self) -> [u64; CounterKind::KEYWORDS.len()] {
        if self.named.is_none() {
            return [0; CounterKind::KEYWORDS.len()];
        }
        CounterKind::KEYWORDS.map(|kind| self.get(kind))
    }
}
