// Direct Oracle behavior; the granted permission follows the exact graveyard card.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
        program: &[Instruction::GrantGraveyardCast(
            GraveyardCastKind::Flashback,
        )],
    }],
    ..CardRules::EMPTY
};
