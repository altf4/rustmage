pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::MENACE.union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::CREATURE),
            TargetSpec::up_to(1, TargetRule::PLAYER),
            TargetSpec::up_to(1, object(PLANESWALKER_KIND)),
        ]),
        program: &[Instruction::DamageAllTargetsScaled(AmountValue::Fixed(1))],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        bound_face: Some(DayNight::Day),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
