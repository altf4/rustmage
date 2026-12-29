pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Discard,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(1),
                    optional_skip: Some(1),
                },
                Instruction::RETURN_TO_HAND,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: None,
            },
            targets: one(TargetRule::your_permanent(LAND_KIND)),
            program: &[
                Instruction::AnimateEarthbendTargets,
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::RegisterEarthbendReturn,
                Instruction::IfEventObjectSubtype {
                    subtype: "Lesson",
                    skip: 1,
                },
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
