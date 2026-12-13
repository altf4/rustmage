pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: generic(2),
                skip: 1,
            },
            Instruction::CopyCapturedSpell {
                count: SpellCopyCount::Fixed(1),
                retarget: true,
            },
        ],
    }],
    ..CardRules::EMPTY
};
