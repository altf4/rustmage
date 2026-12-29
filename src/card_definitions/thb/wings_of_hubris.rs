pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING)],
    }],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            &[
                Instruction::cannot_be_blocked(Subject::Attached),
                Instruction::SacrificeAttachedAtNextEndStep,
            ],
        ),
        ActivatedAbility::equip(generic(1)),
    ],
    ..CardRules::EMPTY
};
