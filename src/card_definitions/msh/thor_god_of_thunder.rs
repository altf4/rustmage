// Direct typed behavior from the complete pinned Oracle and XMage sources.
const GRAVE_SPELL: TargetRule = TargetRule::in_your_graveyard(INSTANT_OR_SORCERY);
const GRAVE_EQUIPMENT: TargetRule = TargetRule::Filtered {
    base: &TargetRule::in_your_graveyard(0),
    predicate: &TargetPredicate::Subtype("Equipment"),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Union(&[GRAVE_SPELL, GRAVE_EQUIPMENT])),
            program: &[Instruction::ExileTargetsPlay { next_turn: true }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Noncreature,
                ordinal: None,
            },
            targets: one(TargetRule::Any),
            program: &[Instruction::damage_amount(AmountValue::CastSpellManaValue)],
        },
    ],
    ..CardRules::EMPTY
};
