pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CreatureOrVehicle(CastRelation::Opponent)),
        &[Instruction::RETURN_TO_HAND, Instruction::draw(1)],
    ),
    triggers: &[],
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
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(
            TargetSpellReduction {
                rule: TargetRule::Object(ObjectTarget {
                    min_mana: 1,
                    max_mana: 1,
                    ..ObjectTarget::ANY
                }),
                discount: ManaCost {
                    colored: [0, 0, 0, 0, 0, 0],
                    generic: 2,
                },
            },
        )],
    }],
    ..CardRules::EMPTY
};
