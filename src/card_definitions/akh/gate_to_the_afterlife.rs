pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            nontoken: true,
            ..DepartureRule::YOUR_CREATURE_DIES
        }),
        &[
            Instruction::gain_life(1),
            Instruction::may(2),
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    )],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(
            StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
            6,
        ),
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::SearchGraveyardHandAndOrLibrary(
                SearchFilter::Name("God-Pharaoh's Gift"),
            )],
        )
    }],
    ..CardRules::EMPTY
};
