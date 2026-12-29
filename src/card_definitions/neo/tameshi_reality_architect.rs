pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ReturnToHand,
                    filter: SacrificeFilter::LAND,
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
            },
            one(TargetRule::ManaValueAtMost {
                base: &TargetRule::in_your_graveyard(ARTIFACT_KIND | ENCHANTMENT_KIND),
                amount: AmountValue::ChosenX,
                maximum: None,
            }),
            &[
                Instruction::ActivationX,
                Instruction::return_targets(ReturnSpec::OWNER),
            ],
        )
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::NoncreaturePermanentsReturnedToHand),
        &[Instruction::draw(1)],
    )],

    ..CardRules::EMPTY
};
