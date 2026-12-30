pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::REACH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::YOURS.with_subtype("Vehicle"),
                Keywords::REACH.union(Keywords::VIGILANCE),
            )),
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter::YOURS.with_subtype("Vehicle")],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            },
        ],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::FirstCombatPhase,
            event: &TriggerCondition::CrewedVehicleAttacks,
        },
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    1,
                    &[ChoiceColor::Red, ChoiceColor::Green],
                ))],
                1,
            ),
            Instruction::AdditionalCombat,
        ],
    )],
    ..CardRules::EMPTY
};
