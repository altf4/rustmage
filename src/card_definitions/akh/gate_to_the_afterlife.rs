pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            nontoken: true,
            ..DepartureRule::YOUR_CREATURE_DIES
        }),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::gain_life(1),
            Instruction::may(2),
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::at_least(
            StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
            6,
        ),
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            tap: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::SearchGraveyardHandAndOrLibrary(
            SearchFilter::Name("God-Pharaoh's Gift"),
        )],
        sorcery: false,
        cycling: false,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
