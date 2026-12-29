pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::WithoutColors(
                1 << ChoiceColor::White.index(),
            )],
            effect: BattlefieldGroupEffect::Tap,
        }],
    }],
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 5,
            cost: ManaCost {
                generic: 0,
                colored: [1, 0, 0, 0, 0, 0],
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
