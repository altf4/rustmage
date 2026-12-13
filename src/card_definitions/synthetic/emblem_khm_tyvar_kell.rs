pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Subtype("Elf"),
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::GrantCastSpellHaste,
            Instruction::Draw(PlayerSet::Controller, 2),
        ],
    }],
    deck_limit: None,
    ..CardRules::EMPTY
};
