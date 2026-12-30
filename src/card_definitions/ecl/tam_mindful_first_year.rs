// Direct typed behavior from complete Oracle and pinned XMage sources.
const GRANT: KeywordGrant =
    KeywordGrant::matching(CreatureFilter::OTHER_YOURS, Keywords::HEXPROOF_OWN_COLORS);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::KeywordGrant(GRANT)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: GROUPS,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::SetColors {
            subject: Subject::Targets,
            colors: ColorValue::Fixed(colors::ALL),
            duration: AnimationDuration::EndOfTurn,
        }],
    )],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Blue])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
