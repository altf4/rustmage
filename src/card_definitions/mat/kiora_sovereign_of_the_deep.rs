pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::VIGILANCE,
    triggers: &[
        TriggeredAbility::ward::<3>(),
        TriggeredAbility::untargeted(
            TriggerCondition::CastFromHand(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::AnyOf(&[
                    CastFilter::Subtype("Kraken"),
                    CastFilter::Subtype("Leviathan"),
                    CastFilter::Subtype("Octopus"),
                    CastFilter::Subtype("Serpent"),
                ]),
                ordinal: None,
            }),
            &[
                Instruction::CastLibraryTopBelowManaValue(AmountValue::CastSpellManaValue),
                Instruction::BottomLookedLibraryRandom,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
