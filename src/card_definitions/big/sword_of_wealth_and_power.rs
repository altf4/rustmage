// Complete Oracle body authored from the paired pinned XMage source.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentKeywords(
                Keywords::PROTECTION_INSTANT_SORCERY,
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::attachment_stats(2, 2)],
        },
    ],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER,
            &[
                Instruction::create_tokens(Card(5302), 1),
                Instruction::CopyNextInstantSorcery { ability: 1 },
            ],
        ),
        TriggeredAbility::DELAYED_SPELL_COPY,
    ],
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};
