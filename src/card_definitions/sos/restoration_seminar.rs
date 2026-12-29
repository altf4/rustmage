// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: PERMANENT_KINDS,
            nonland: true,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        &[
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::Paradigm { ability: 0 },
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::CastParadigmCopy],
    )],
    ..CardRules::EMPTY
};
