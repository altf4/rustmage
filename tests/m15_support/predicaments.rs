use rustmage_core::cards::{
    authored::{CardExtras, CardRules},
    *,
};

pub(super) const WATCH: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    extras: &CardExtras {
        opening_hand_battlefield: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::GuessHandManaValueCastFree { greater_than: 4 }],
    )],
    ..CardRules::EMPTY
};
