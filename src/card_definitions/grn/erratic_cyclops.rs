pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 8),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GrowScaled {
            subject: Subject::Source,
            amount: AmountValue::CastSpellManaValue,
            power: 1,
            toughness: 0,
        }],
    }],
    ..CardRules::EMPTY
};
