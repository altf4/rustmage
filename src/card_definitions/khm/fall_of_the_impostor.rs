const FALL_COUNTER: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::Chapter { number: 1 },
    targets: TargetPlan::Single(TargetSpec {
        rule: TargetRule::Creature,
        min: 0,
        max: 1,
    }),
    program: &[Instruction::PutCounters {
        subject: Subject::Targets,
        kind: CounterKind::PlusOne,
        amount: 1,
    }],
};
const FALL_EXILE: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::Chapter { number: 3 },
    targets: one(TargetRule::Player {
        opponent_only: true,
    }),
    program: &[Instruction::ChooseObjects {
        kind: EffectChoiceKind::ExileTargetPlayersGreatestPowerCreature,
        players: PlayerSet::Controller,
        filter: SacrificeFilter {
            source_only: false,
            kinds: 1,
            nonland: false,
            other: false,
            tokens: None,
            artifact_enchantment_or_token: false,
            subtype: None,
            keywords: Keywords::NONE,
        },
        amount: 1,
        optional_skip: None,
    }],
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        FALL_COUNTER,
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            ..FALL_COUNTER
        },
        FALL_EXILE,
    ],
    ..CardRules::EMPTY
};
