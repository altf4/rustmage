pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfKicked,
        targets: TargetPlan::NONE,
        program: &[Instruction::Search(SearchSpec {
            filter: SearchFilter::AllOf(&[
                SearchFilter::Land,
                SearchFilter::AnyOf(&[
                    SearchFilter::Subtype("Plains"),
                    SearchFilter::Subtype("Island"),
                    SearchFilter::Subtype("Swamp"),
                    SearchFilter::Subtype("Mountain"),
                    SearchFilter::Subtype("Forest"),
                ]),
            ]),
            maximum: 1,
            destination: SearchDestination::Hand,
            tapped: false,
            reveal: true,
        })],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [0, 0, 0, 1, 0, 0],
            tap: true,
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    kinds: 2,
                    keywords: Keywords::NONE,
                    nonland: false,
                    source_only: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            }),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 0, 0, 0, 1, 0],
            generic: 0,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
