// Exact graveyard-card permission uses its printed cost and survives the Mage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
        program: &[Instruction::GrantGraveyardCast(
            GraveyardCastKind::Harmonize,
        )],
    }],
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
