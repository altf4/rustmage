pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::OtherThanSource],
            effect: BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(3),
                players: GroupDamagePlayers::None,
                target_amount: 0,
                exile_if_dies: None,
            },
        },
    ])],
    ..CardRules::EMPTY
};
