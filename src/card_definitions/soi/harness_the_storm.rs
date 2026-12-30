pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CastFromHand(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        }),
        targets: one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(0),
            predicate: &TargetPredicate::SharesNameWithCastSpell,
        }),
        program: &[Instruction::CastTargetedGraveyardPaid {
            spend_any_mana: false,
            exile_on_graveyard: false,
        }],
    }],
    ..CardRules::EMPTY
};
