pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::MENACE.union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::CREATURE),
            TargetSpec::up_to(1, TargetRule::PLAYER),
            TargetSpec::up_to(1, object(PLANESWALKER_KIND)),
        ]),
        program: &[Instruction::DamageAllTargetsScaled(AmountValue::Fixed(2))],
    }],
    extras: &CardExtras {
        bound_face: Some(DayNight::Night),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
