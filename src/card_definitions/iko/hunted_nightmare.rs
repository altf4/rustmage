pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::CounterDistribution {
                kind: CounterKind::Deathtouch,
                filter: BattlefieldFilter {
                    kinds: 1,
                    relation: 0,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                },
            },
            players: PlayerSet::Targeted,
            amount: AmountValue::Fixed(1),
            optional_skip: None,
            filter: SacrificeFilter::ANY,
        }],
    }],
    ..CardRules::EMPTY
};
