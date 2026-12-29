// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(ARTIFACT_KIND)),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: AmountValue::ChosenX,
            },
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::Kinds(CREATURE_KIND),
                skip: 1,
            },
            Instruction::Skip(3),
            Instruction::IfSubjectSubtype {
                subject: Subject::Targets,
                subtype: "Vehicle",
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Named(&["Construct"]),
                    base: Some((0, 0)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::Permanent,
                },
            ),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
