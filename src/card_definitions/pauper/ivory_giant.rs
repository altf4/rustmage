pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::WithoutColors(colors::WHITE)],
            effect: BattlefieldGroupEffect::Tap,
        },
    ])],
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 5,
            cost: ManaCost::with_symbols(0, &[ChoiceColor::White]),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
