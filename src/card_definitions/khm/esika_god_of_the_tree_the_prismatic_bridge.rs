const ANY: ManaProduction = ManaProduction::any_color(1);
const MANA: ActivatedAbility = ActivatedAbility::tap(&[Instruction::AddMana(ANY)]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::VIGILANCE,
    activated: &[MANA],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::OtherControlledLegendaryCreatureKeywords(Keywords::VIGILANCE),
            StaticAbilityFragment::tap_mana(ManaRecipients::OtherControlledLegendaryCreatures, ANY),
        ],
    }],
    ..CardRules::EMPTY
};
