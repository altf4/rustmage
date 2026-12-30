// Only compiled into tests. This incomplete synthetic fixture is never admitted.
#[cfg(feature = "test-support")]
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::YouManifestDread, &[]),
        TriggeredAbility::untargeted(TriggerCondition::SelfTurnedFaceUp, &[]),
        TriggeredAbility::untargeted(TriggerCondition::PermanentYouControlTurnedFaceUp, &[]),
        TriggeredAbility::untargeted(TriggerCondition::SelfExiledWhileCrafting, &[]),
    ],
    extras: &CardExtras {
        borrows_exiled_activations: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
#[cfg(not(feature = "test-support"))]
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Unsupported,
    ..CardRules::EMPTY
};
