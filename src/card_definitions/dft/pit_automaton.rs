// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedExhaustAbilityActivated,
        &[Instruction::CopyCapturedActivatedAbility],
    )],
    activated: &[
        ActivatedAbility::TAP_TWO_COLORLESS_FOR_ACTIVATIONS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(2)),
            &[Instruction::CopyNextExhaustAbility { ability: 0 }],
        ),
    ],
    keywords: Keywords::DEFENDER,
    ..CardRules::EMPTY
};
