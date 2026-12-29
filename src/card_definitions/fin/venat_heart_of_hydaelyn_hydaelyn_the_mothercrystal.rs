pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Legendary,
            ordinal: None,
        }),
        &[Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(7))
            },
            one(TargetRule::NONLAND_PERMANENT),
            &[Instruction::EXILE, Instruction::TransformSource],
        )
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
