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
            ActivationCost::mana_and_tap(generic(2)).with_self_sacrifice(),
            &[Instruction::SearchGraveyardHandAndOrLibrary(
                SearchFilter::Name("God-Pharaoh's Gift"),
            )],
        )
    }],
    ..CardRules::EMPTY
};
