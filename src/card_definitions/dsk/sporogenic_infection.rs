pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeExceptSourceAttachment,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::AttachedCreatureDamaged,
            targets: TargetPlan::NONE,
            program: &[Instruction::DestroyEventPermanent],
        },
    ],
    ..CardRules::EMPTY
};
