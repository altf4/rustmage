pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::VIGILANCE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay(CounterSubject::Related, 3)],
        },
        TriggeredAbility {
            condition: TriggerCondition::CastFromHand(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::AnyOf(&[
                    CastFilter::Subtype("Kraken"),
                    CastFilter::Subtype("Leviathan"),
                    CastFilter::Subtype("Octopus"),
                    CastFilter::Subtype("Serpent"),
                ]),
                ordinal: None,
            }),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::CastLibraryTopBelowManaValue(AmountValue::CastSpellManaValue),
                Instruction::BottomLookedLibraryRandom,
            ],
        },
    ],
    ..CardRules::EMPTY
};
