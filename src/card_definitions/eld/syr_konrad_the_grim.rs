const HIT: &[Instruction] = &[Instruction::damage_players(PlayerSet::Opponent, 1)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CreatureDies {
                relation: CastRelation::Any,
                other: true,
                nontoken: false,
                subtype: None,
            },
            targets: TargetPlan::NONE,
            program: HIT,
        },
        TriggeredAbility {
            condition: TriggerCondition::CreatureCardEntersAnyGraveyardExceptFromBattlefield,
            targets: TargetPlan::NONE,
            program: HIT,
        },
        TriggeredAbility {
            condition: TriggerCondition::CreatureCardLeavesYourGraveyard,
            targets: TargetPlan::NONE,
            program: HIT,
        },
    ],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 1, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Mill(PlayerSet::Each, MillAmount::Fixed(1))],
    }],
    ..CardRules::EMPTY
};
