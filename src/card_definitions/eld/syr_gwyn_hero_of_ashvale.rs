pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::VIGILANCE.union(Keywords::MENACE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledEquippedCreatureAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::LoseLife(PlayerSet::Controller, 1),
        ],
    }],
    // The Equipment is the source of the granted equip ability.
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::creature_you_control(),
            predicate: &TargetPredicate::Subtype("Knight"),
        }),
        program: &[Instruction::AttachSource],
        guard: ActivationGuard::Always,
        exhaust: false,
        cycling: false,
        sorcery: true,
        once_per_turn: false,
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
