const INCUBATE: Instruction = Instruction::CreateTokensEnteringWithCounters {
    token: Card::from_catalogue_id(6068),
    amount: 1,
    kind: CounterKind::PlusOne,
    counters: AmountValue::Fixed(2),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        &[Instruction::modal(&[
            SpellMode::untargeted("Incubate twice", &[INCUBATE, INCUBATE]),
            SpellMode::untargeted(
                "Transform controlled Incubators",
                &[Instruction::TransformPermanents(TransformationFilter {
                    permanents: BattlefieldFilter {
                        subtype: Some("Incubator"),
                        ..BattlefieldFilter::YOURS
                    },
                    tokens_only: true,
                })],
            ),
            SpellMode::untargeted(
                "Grant first strike and deathtouch",
                &[Instruction::grant_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter {
                        subtype: Some("Phyrexian"),
                        ..BattlefieldFilter::YOURS
                    }]),
                    Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH),
                )],
            ),
        ])],
    )],
    ..CardRules::EMPTY
};
