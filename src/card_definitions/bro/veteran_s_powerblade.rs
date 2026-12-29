pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 0)],
    }],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White])),
                one(TargetRule::Filtered {
                    base: &TargetRule::YOUR_CREATURE,
                    predicate: &TargetPredicate::Subtype("Soldier"),
                }),
                &[Instruction::Equip(EquipMode::Standard)],
            )
        },
        ActivatedAbility::equip(generic(2)),
    ],
    ..CardRules::EMPTY
};
