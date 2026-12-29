// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::MayBehold {
                subtype: "Dragon",
                skip: 1,
            },
            Instruction::create_tokens(Card(5302), 1),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::subtypes(&["Dragon"])),
            &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                Instruction::ChangeForm {
                    subject: Subject::Source,
                    mode: AnimationTypeMode::PreserveCardTypes,
                    spec: &AnimationSpec {
                        artifact: false,
                        creature_types: AnimationCreatureTypes::Additional(&["Dragon"]),
                        base: None,
                        keywords: Keywords::FLYING,
                        duration: AnimationDuration::EndOfTurn,
                    },
                    colors: None,
                    base_size: None,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
