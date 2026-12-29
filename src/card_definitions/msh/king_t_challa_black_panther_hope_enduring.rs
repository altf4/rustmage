// Complete front face; physical identity and explicit face facts are pinned beside it.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardDrawn {
            relation: CastRelation::Any,
            ordinal: Some(2),
        },
        &[Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                4,
                &[ChoiceColor::White, ChoiceColor::Blue],
            )),
            &[Instruction::TransformSource],
        )
    }],
    ..CardRules::EMPTY
};
