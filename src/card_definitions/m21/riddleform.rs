pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[
            Instruction::may(1),
            Instruction::animate(
                Subject::Source,
                &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Sphinx"]),
                    base: Some((3, 3)),
                    keywords: Keywords::FLYING,
                    duration: AnimationDuration::EndOfTurn,
                },
            ),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
        &[Instruction::scry(1)],
    )],
    ..CardRules::EMPTY
};
