// Direct Oracle and pinned XMage rules; gated pending integration validation.
const TOKENS: CreatureFilter = CreatureFilter {
    tokens: Some(true),
    ..CreatureFilter::YOURS
};
const VIGILANCE: KeywordGrant = KeywordGrant::matching(TOKENS, Keywords::VIGILANCE);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::CreatureGroupBonus {
            filters: &[TOKENS],
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        },
        StaticAbilityFragment::KeywordGrant(VIGILANCE),
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    activated: &[
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality::restricted(ManaRestriction::PlaneswalkerSpell),
        })]),
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    discard: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White]))
                },
                one(TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::AttackingOrBlocking,
                }),
                &[Instruction::damage(4)],
            )
        },
    ],
    ..CardRules::EMPTY
};
