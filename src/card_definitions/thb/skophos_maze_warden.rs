pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Source,
            power: 1,
            toughness: -1,
        }],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherCreatureTargetedByControlledLandAbility {
            name: "Labyrinth of Skophos",
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayIfSourceCanFightEventCreature { skip: 1 },
            Instruction::FightEventCreature,
        ],
    }],
    ..CardRules::EMPTY
};
