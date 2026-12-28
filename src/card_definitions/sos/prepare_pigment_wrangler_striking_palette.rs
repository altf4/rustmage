// Whole-card typed Oracle behavior; complete XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CopyNextInstantSorcery { ability: 0 }],
    ),
    triggers: &[TriggeredAbility::DELAYED_SPELL_COPY],
    extras: &CardExtras {
        prepared_identity: Some("@prepare/pigment_wrangler_striking_palette"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
