pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 1)],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(generic(3)),
            one(TargetRule::YOUR_CREATURE),
            &[
                Instruction::EquipDiscardAlternative,
                Instruction::AttachSource,
            ],
        )
    }],
    ..CardRules::EMPTY
};
