const SPIRIT: Card = Card::from_catalogue_id(5477);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 3,
            mana_component: true,
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                tokens: Some(false),
                ..SacrificeFilter::OTHER_CREATURE
            })),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(SPIRIT, 1)],
        sorcery: false,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(SPIRIT, 3)],
    }],
    ..CardRules::EMPTY
};
