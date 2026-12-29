// Full frozen Oracle and pinned Java. Worthiness restricts equip targets, not other attachments.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::Replacement(
        0,
        ReplacementSpec::DoubleEquippedDamage,
    )],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::CREATURE),
        program: &[Instruction::damage(4)],
    }],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana(generic(1)),
                one(TargetRule::Filtered {
                    base: &TargetRule::Filtered {
                        base: &TargetRule::Filtered {
                            base: &TargetRule::YOUR_CREATURE,
                            predicate: &TargetPredicate::Legendary,
                        },
                        predicate: &TargetPredicate::WithoutSubtype("Villain"),
                    },
                    predicate: &TargetPredicate::Colors(colors::WHITE | colors::RED),
                }),
                &[Instruction::Equip(EquipMode::Standard)],
            )
        },
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    discard: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
                },
                &[Instruction::damage_group(
                    BattlefieldGroup::CREATURES,
                    AmountValue::Fixed(2),
                )],
            )
        },
    ],
    ..CardRules::EMPTY
};
