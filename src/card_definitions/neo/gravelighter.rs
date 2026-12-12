pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::CreaturesDiedThisTurn),
                minimum: 1,
                skip: 2,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::Skip(1),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Each,
                amount: 1,
                optional_skip: None,
                filter: SacrificeFilter {
                    kinds: 1,
                    other: false,
                    keywords: Keywords::NONE,
                    nonland: false,
                    source_only: false,
                    tokens: None,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
