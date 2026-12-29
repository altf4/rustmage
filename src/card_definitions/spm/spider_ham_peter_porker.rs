// Oracle and pinned XMage evidence are recorded in the paired provenance.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(5246), 1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[
                CreatureFilter::OTHER_YOURS.with_subtype("Spider"),
                CreatureFilter::OTHER_YOURS.with_subtype("Boar"),
                CreatureFilter::OTHER_YOURS.with_subtype("Bat"),
                CreatureFilter::OTHER_YOURS.with_subtype("Bear"),
                CreatureFilter::OTHER_YOURS.with_subtype("Bird"),
                CreatureFilter::OTHER_YOURS.with_subtype("Cat"),
                CreatureFilter::OTHER_YOURS.with_subtype("Dog"),
                CreatureFilter::OTHER_YOURS.with_subtype("Frog"),
                CreatureFilter::OTHER_YOURS.with_subtype("Jackal"),
                CreatureFilter::OTHER_YOURS.with_subtype("Lizard"),
                CreatureFilter::OTHER_YOURS.with_subtype("Mouse"),
                CreatureFilter::OTHER_YOURS.with_subtype("Otter"),
                CreatureFilter::OTHER_YOURS.with_subtype("Rabbit"),
                CreatureFilter::OTHER_YOURS.with_subtype("Raccoon"),
                CreatureFilter::OTHER_YOURS.with_subtype("Rat"),
                CreatureFilter::OTHER_YOURS.with_subtype("Squirrel"),
                CreatureFilter::OTHER_YOURS.with_subtype("Turtle"),
                CreatureFilter::OTHER_YOURS.with_subtype("Wolf"),
            ],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    ..CardRules::EMPTY
};
