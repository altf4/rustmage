pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::TokensEnterYou),
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5613), 1)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 1,
            mana_component: true,
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                ..SacrificeFilter::OTHER_CREATURE
            })),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
