pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledUntappedCreatureKeywords {
                other: true,
                keywords: Keywords::HEXPROOF,
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledTappedKeywords {
                other: true,
                keywords: Keywords::DEATHTOUCH,
            }],
        },
    ],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND | LAND_KIND,
            other: true,
            ..ObjectTarget::YOURS
        })),
        &[Instruction::Untap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
