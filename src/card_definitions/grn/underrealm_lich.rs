// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ReplaceDrawWithTopThreeChooseHandRestGraveyard],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            life: 4,
            ..ActivationCost::ZERO
        },
        &[
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::INDESTRUCTIBLE,
            },
            Instruction::Tap(Subject::Source),
        ],
    )],
    ..CardRules::EMPTY
};
