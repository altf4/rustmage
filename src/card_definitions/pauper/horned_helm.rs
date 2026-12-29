pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::equip(generic(1)),
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green; 2])),
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::AttachSource],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 1),
            StaticAbilityFragment::AttachmentKeywords(Keywords::TRAMPLE),
        ],
    }],

    ..CardRules::EMPTY
};
