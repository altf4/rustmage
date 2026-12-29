pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::MUTATE
        .union(Keywords::DEATHTOUCH)
        .union(Keywords::LIFELINK),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[
                ManaCost::with_symbols(
                    4,
                    &[ChoiceColor::Black, ChoiceColor::Black, ChoiceColor::Green],
                ),
                ManaCost::with_symbols(
                    4,
                    &[ChoiceColor::White, ChoiceColor::Black, ChoiceColor::Black],
                ),
            ],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfMutates,
        targets: TargetPlan::up_to(
            usize::MAX,
            TargetRule::Grouped {
                base: &TargetRule::in_your_graveyard(CREATURE_KIND),
                constraint: TargetGroupConstraint::TotalPowerAtMost(10),
            },
        ),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    ..CardRules::EMPTY
};
