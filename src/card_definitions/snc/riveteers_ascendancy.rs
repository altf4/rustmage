pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Sacrificed {
            own_turn: false,
            filter: SacrificeFilter::CREATURE,
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(CREATURE_KIND),
            predicate: &TargetPredicate::ManaValueLessThanEvent { other: false },
        }),
        program: &[
            Instruction::MayOncePerAbilityEachTurn { skip: 2 },
            Instruction::RecordOncePerTurn,
            Instruction::return_targets(ReturnSpec::OWNER.tapped()),
        ],
    }],
    ..CardRules::EMPTY
};
