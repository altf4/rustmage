pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_PERMANENTS,
            predicates: &[TargetPredicate::Snow],
            effect: BattlefieldGroupEffect::UNTAP,
        },
    ])],
    ..CardRules::EMPTY
};
