const fn hybrid(black: u32) -> ManaCost {
    ManaCost {
        generic: 0,
        colored: [0, 0, black, 0, 4 - black, 0],
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(11, 10),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksOrBlocks,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::Sacrifice,
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                kinds: 1,
                other: false,
                source_only: false,
                nonland: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
                keywords: Keywords::NONE,
            },
            amount: 1,
            optional_skip: None,
        }],
    }],
    extras: &CardExtras {
        cost_alternatives: &[hybrid(1), hybrid(2), hybrid(3), hybrid(4)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
