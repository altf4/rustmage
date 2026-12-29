pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: Some(2),
            },
            &[
                Instruction::may_sacrifice(SacrificeFilter::ARTIFACT, 1),
                Instruction::FlipCoinForCapturedSpell { win: 1, loss: 2 },
            ],
        ),
        TriggeredAbility::DELAYED_SPELL_COPY,
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Any),
            program: &[Instruction::damage_amount(AmountValue::CastSpellManaValue)],
        },
    ],
    ..CardRules::EMPTY
};
