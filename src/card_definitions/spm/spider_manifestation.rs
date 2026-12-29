pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::ManaValueMinimum {
                filter: &CastFilter::Any,
                minimum: 4,
            },
            ordinal: None,
        },
        &[Instruction::Untap(Subject::Source)],
    )],
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::RED | colors::GREEN },
    >()],
    keywords: Keywords::REACH,
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Red])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
