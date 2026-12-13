pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Antimagic Cone",
                targets: TargetPlan::NONE,
                program: &[Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Sacrifice,
                    filter: SacrificeFilter {
                        kinds: 32,
                        other: false,
                        subtype: None,
                        source_only: false,
                        nonland: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        keywords: Keywords::NONE,
                    },
                    players: PlayerSet::Opponent,
                    amount: 1,
                    optional_skip: None,
                }],
            },
            SpellMode {
                text: "Fear Ray",
                targets: TargetPlan::NONE,
                program: &[Instruction::BoostControlledPermanents {
                    filter: ControlledPermanentFilter {
                        all_kinds: 1,
                        legendary: false,
                        subtype: None,
                    },
                    stats: Stats {
                        power: 0,
                        toughness: 0,
                    },
                    keywords: Keywords::MENACE,
                }],
            },
        ])],
    }],

    ..CardRules::EMPTY
};
