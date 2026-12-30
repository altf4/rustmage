// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: Some(2),
        },
        &[
            Instruction::CopyCapturedSpell {
                count: SpellCopyCount::Fixed(1),
                retarget: false,
                modification: CapturedSpellModification::None,
            },
            Instruction::SuspendCapturedSpell { time: 4 },
        ],
    )],
    ..CardRules::EMPTY
};
