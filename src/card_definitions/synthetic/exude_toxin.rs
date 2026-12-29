pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::WithoutSubtype("Dragon")],
            effect: BattlefieldGroupEffect::Modify {
                power: -1,
                toughness: -1,
                amount: AmountValue::ChosenX,
                keywords: Keywords::NONE,
            },
        }],
    ),
    extras: &CardExtras {
        omen_parent: Some(Card(3717)),
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
