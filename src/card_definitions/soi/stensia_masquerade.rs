pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                attacking: true,
                ..CreatureFilter::YOURS
            },
            Keywords::FIRST_STRIKE,
        ))],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::PlayerDamaged {
                subject: DamageSubject::ControlledSubtypes(&["Vampire"]),
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            &[Instruction::put_counters(
                Subject::DamageDealer,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Madness,
            &[Instruction::OfferMadnessCast(ManaCost::with_symbols(
                2,
                &[ChoiceColor::Red],
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
