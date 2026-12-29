pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::ZERO,
                one(TargetRule::YOUR_CREATURE),
                &[Instruction::EquipPayLifeForHand, Instruction::AttachSource],
            )
        },
        ActivatedAbility::equip(generic(2)),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::GrowEquippedOrControlledNamedByHand("Vecna"),
            amount: AmountValue::Fixed(1),
            players: PlayerSet::Controller,
            filter: SacrificeFilter::CREATURE,
            optional_skip: None,
        }],
    )],
    ..CardRules::EMPTY
};
