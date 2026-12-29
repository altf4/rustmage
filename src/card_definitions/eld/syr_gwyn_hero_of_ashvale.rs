pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::VIGILANCE.union(Keywords::MENACE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledEquippedCreatureAttacks,
        &[Instruction::draw(1), Instruction::lose_life(1)],
    )],
    // The Equipment is the source of the granted equip ability.
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::ZERO),
            one(TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::Subtype("Knight"),
            }),
            &[Instruction::Equip(EquipMode::Standard)],
        )
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledSubtypeActivation {
            subtype: "Equipment",
            ability: 0,
        }],
    }],
    ..CardRules::EMPTY
};
