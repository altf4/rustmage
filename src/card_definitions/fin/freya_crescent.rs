// The source's controller determines flying and the mana lot retains its restriction.
const JUMP: KeywordGrant = KeywordGrant::source(Keywords::FLYING).during_your_turn();

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(JUMP)],
    }],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::colored(ChoiceColor::Red, 1),
            quality: &ManaQuality::restricted(ManaRestriction::EquipmentSpellOrEquip),
        },
    )])],
    ..CardRules::EMPTY
};
