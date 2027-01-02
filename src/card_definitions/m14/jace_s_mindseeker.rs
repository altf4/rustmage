pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::mill(PlayerSet::Targeted, 5),
            Instruction::CastOneMilledSpellFree {
                spell_kinds: INSTANT_OR_SORCERY,
            },
        ],
    }],
    ..CardRules::EMPTY
};
