pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::Keyword(Keywords::FLYING)],
            effect: BattlefieldGroupEffect::Damage {
                amount: AmountValue::ChosenX,
                players: GroupDamagePlayers::None,
                target_amount: 0,
                exile_if_dies: None,
            },
        }],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
