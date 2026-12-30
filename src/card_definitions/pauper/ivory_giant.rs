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
            cost: ManaCost::WHITE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
