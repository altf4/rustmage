// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::create_tokens(Card(5246), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[
                Instruction::may_sacrifice(
                    SacrificeFilter {
                        subtype: Some("Food"),
                        ..SacrificeFilter::ARTIFACT
                    },
                    1,
                ),
                Instruction::affect_group(
                    BattlefieldGroup::Creatures(&[CreatureFilter {
                        attacking: true,
                        ..CreatureFilter::ANY
                    }]),
                    BattlefieldGroupEffect::Modify {
                        power: 1,
                        toughness: 1,
                        amount: AmountValue::Fixed(1),
                        keywords: Keywords::TRAMPLE,
                    },
                ),
            ],
        },
    ],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    ..CardRules::EMPTY
};
