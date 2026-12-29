// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::AnyOf(&[CastFilter::Noncreature, CastFilter::Subtype("Otter")]),
            ordinal: None,
        }),
        &[
            Instruction::may_if(OptionalCondition::LibraryNotEmpty, 1),
            Instruction::exile_and_play_this_turn(1),
        ],
    )],
    ..CardRules::EMPTY
};
