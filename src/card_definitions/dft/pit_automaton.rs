// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedExhaustAbilityActivated,
        &[Instruction::CopyCapturedActivatedAbility],
    )],
    activated: &[
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::colorless(2),
            quality: &ManaQuality::restricted(ManaRestriction::AbilityActivation),
        })]),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::CopyNextExhaustAbility { ability: 0 }],
        ),
    ],
    keywords: Keywords::DEFENDER,
    ..CardRules::EMPTY
};
