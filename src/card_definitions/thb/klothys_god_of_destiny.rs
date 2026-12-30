pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
            colors: colors::RED | colors::GREEN,
            minimum: 7,
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_FIRST_MAIN,
        targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[
            Instruction::exile_checking_type(LAND_KIND),
            Instruction::if_any_counted(2),
            Instruction::AddMana(ManaProduction::Choice {
                mask: colors::RED | colors::GREEN,
                amount: 1,
            }),
            Instruction::Skip(2),
            Instruction::gain_life(2),
            Instruction::damage_players(PlayerSet::Opponent, 2),
        ],
    }],
    ..CardRules::EMPTY
};
