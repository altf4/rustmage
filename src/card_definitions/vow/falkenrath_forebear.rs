pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLYING.union(Keywords::CANT_BLOCK),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5346), 1)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        cost: ActivationCost {
            generic: 0,
            colored: [0, 0, 1, 0, 0, 0],
            mana_component: true,
            tap: false,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificePermanents(2),
                filter: SacrificeFilter {
                    subtype: Some("Blood"),
                    tokens: Some(true),
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSource(ReturnSpec::OWNER)],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::Always,
    }],
    ..CardRules::EMPTY
};
