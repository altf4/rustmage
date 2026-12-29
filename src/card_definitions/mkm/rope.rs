pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 2),
            StaticAbilityFragment::AttachmentKeywords(Keywords::REACH),
            StaticAbilityFragment::AttachmentRule(Keywords::MAX_ONE_BLOCKER),
        ],
    }],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(2)).with_self_sacrifice(),
            &[Instruction::draw(1)],
        ),
        ActivatedAbility::equip(generic(3)),
    ],
    ..CardRules::EMPTY
};
