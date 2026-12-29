pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ReturnToHand,
                filter: SacrificeFilter::LAND,
            }),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        targets: one(TargetRule::ManaValueAtMost {
            base: &TargetRule::in_your_graveyard(ARTIFACT_KIND | ENCHANTMENT_KIND),
            amount: AmountValue::ChosenX,
            maximum: None,
        }),
        program: &[
            Instruction::ActivationX,
            Instruction::return_targets(ReturnSpec::OWNER),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(
            &TriggerCondition::NoncreaturePermanentsReturnedToHand,
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],

    ..CardRules::EMPTY
};
