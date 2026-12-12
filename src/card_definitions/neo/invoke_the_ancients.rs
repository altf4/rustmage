const KINDS: &[CounterKind] = &[
    CounterKind::Vigilance,
    CounterKind::Reach,
    CounterKind::Trample,
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokensScaledRememberEntrants {
                token: Card(7501),
                amount: AmountValue::Fixed(2),
                tapped: false,
            },
            Instruction::ChooseCounterKindForEachRememberedEntrant(KINDS),
        ],
    ),
    ..CardRules::EMPTY
};
