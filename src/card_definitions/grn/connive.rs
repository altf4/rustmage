pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::PowerAtMost(2),
        }),
        &[Instruction::GainControl {
            subject: Subject::Targets,
            controller: PlayerSet::Controller,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card(11508)),
        cost_alternatives: &[
            ManaCost {
                colored: [0, 2, 0, 0, 0, 0],
                generic: 2,
            },
            ManaCost {
                colored: [0, 1, 1, 0, 0, 0],
                generic: 2,
            },
            ManaCost {
                colored: [0, 0, 2, 0, 0, 0],
                generic: 2,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
