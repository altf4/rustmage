pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::ENCHANTMENT)),
    aura: Some(AuraSpec {
        kinds: ENCHANTMENT_KIND,
        relation: CastRelation::Any,
    }),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            guard: StepGuard::AttachedControllerTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        &[
            Instruction::MayPayCosts {
                payer: PlayerSet::Active,
                costs: &[ResolutionCost::mana(generic(2))],
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::LoseLife(PlayerSet::Active, AmountValue::Fixed(2)),
        ],
    )],
    activated: &[ActivatedAbility::cycling(generic(2))],

    ..CardRules::EMPTY
};
