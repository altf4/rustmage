const EQUIP: ActivatedAbility = ActivatedAbility::equip(generic(3));

const BONUS: Stats = Stats {
    power: 1,
    toughness: 2,
};
const STATIC: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::AttachmentStats(BONUS)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                ..EQUIP.cost
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::Subtype("Detective"),
            }),
            ..EQUIP
        },
        EQUIP,
    ],
    static_groups: STATIC,
    ..CardRules::EMPTY
};
