const ACTIVATION: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::YOUR_GRAVEYARD
            }),
            predicate: &TargetPredicate::WithoutKinds(1),
        }),
        program: &[
            Instruction::ExileGraveTargetsLinked,
            Instruction::create_tokens(Card::from_catalogue_id(5472), 1),
        ],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [1, 0, 0, 1, 0, 0],
            generic: 1,
            mana_component: true,
            tap: true,
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                subtype: Some("Spirit"),
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::LinkedExileCard {
            ability_origin: None,
        }),
        program: &[Instruction::GrantExiledTargetFreeCastWithBottomReplacement],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
