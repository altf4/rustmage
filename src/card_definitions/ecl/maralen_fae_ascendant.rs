// Direct typed behavior from full Oracle, pinned XMage watcher and current casting rules.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::enters_you(EntryPredicate::SourceOr(
            &EntryPredicate::subtypes(&["Elf", "Faerie"]),
        )),
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::ExileTargetLibraryLinked(2)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::LinkedExileFreeCastBySubtypeUnion(&[
            "Elf", "Faerie",
        ])],
    }],
    ..CardRules::EMPTY
};
