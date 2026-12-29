// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::graveyard(
            INSTANT_OR_SORCERY,
            TargetRelation::Any,
        )),
        program: &[Instruction::CastTargetedGraveyardPaid {
            spend_any_mana: true,
            exile_on_graveyard: true,
        }],
    }],
    ..CardRules::EMPTY
};
