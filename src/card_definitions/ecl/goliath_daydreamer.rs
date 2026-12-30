// Direct typed behavior from complete Oracle, XMage and successful-resolution rules.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::CastFromHand(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::InstantSorcery,
                ordinal: None,
            }),
            &[Instruction::MarkCastDreamExile],
        ),
        TriggeredAbility::attacks(&[Instruction::CastOwnedDreamCard]),
    ],
    ..CardRules::EMPTY
};
