pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrAttacks,
        &[
            Instruction::CollectEvidence {
                threshold: 4,
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(5685), 2),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificePermanents(4),
                filter: SacrificeFilter {
                    tokens: Some(true),
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::ZERO
        },
        &[
            Instruction::surveil(2),
            Instruction::draw(2),
            Instruction::gain_life(2),
        ],
    )],
    ..CardRules::EMPTY
};
