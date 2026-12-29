pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Legendary,
            ordinal: None,
        },
        &[Instruction::Untap(Subject::Source)],
    )],
    activated: &[
        ActivatedAbility::tap(&[Instruction::draw(1), Instruction::discard(1)]),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Black])),
                &[
                    Instruction::PhyrexianActivationCost(ChoiceColor::Black),
                    Instruction::TransformSource,
                ],
            )
        },
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
