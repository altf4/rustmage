pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                colored: [0, 3, 0, 0, 1, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 2, 0, 0, 2, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 1, 0, 0, 3, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 0, 0, 4, 0],
                generic: 0,
            },
        ],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::ManaValueMinimum {
                filter: &CastFilter::Any,
                minimum: 5,
            },
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
