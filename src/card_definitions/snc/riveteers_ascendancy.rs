pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Sacrificed {
            own_turn: false,
            filter: SacrificeFilter::CREATURE,
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::ManaValueLessThanEvent { other: false },
        })),
        program: &[
            Instruction::MayOncePerAbilityEachTurn { skip: 2 },
            Instruction::RecordOncePerTurn,
            Instruction::ReturnTargets(ReturnSpec::OWNER.tapped()),
        ],
    }],
    ..CardRules::EMPTY
};
