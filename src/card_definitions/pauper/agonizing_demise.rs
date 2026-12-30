pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::WithoutColors(colors::BLACK),
        }),
        &[
            Instruction::DESTROY_WITHOUT_REGENERATION,
            Instruction::IfKicked { skip: 1 },
            Instruction::DamagePlayers(
                PlayerSet::TargetController,
                AmountValue::TargetCreaturePower,
            ),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
