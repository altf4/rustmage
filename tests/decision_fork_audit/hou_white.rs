use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const GRACE: CardRules = CardRules {
        aura: Some(AuraSpec {
            kinds: 1,
            relation: 0,
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 0,
                    toughness: 0,
                },
                keywords: Keywords::NONE,
            },
        }),
        effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(
            TargetRule::creature_you_control(),
        ))),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::RedirectPlayerAndControlledPermanentDamageToEnchantedCreatureThisTurn,
            ],
        }],
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&[
        "Cartouche of Knowledge",
        "Cartouche of Strength",
        "Centaur Courser",
        "Trained Armodon",
        "Shock",
    ])
    .rules("Cartouche of Knowledge", &GRACE)
    .rules("Cartouche of Strength", &GRACE)
    .start(audit);
    t.resolve("Centaur Courser");
    t.resolve("Trained Armodon");
    let first = t.id("Centaur Courser");
    let second = t.id("Trained Armodon");
    for (aura, recipient) in [
        ("Cartouche of Knowledge", first),
        ("Cartouche of Strength", second),
    ] {
        t.cast(aura, Some(Target::Card(recipient)));
        t.pass();
        t.pass();
    }
    t.cast("Shock", Some(Target::Player(P0)));
    t.pass();
    assert_eq!(t.kind(), K::Replacement);
    let view = t.game().observe(P0).replacement_choice.unwrap();
    let choices = view.creature_damage_redirections;
    assert_eq!(choices.len(), 2);
    let chosen = choices
        .iter()
        .find(|choice| choice.recipient.card == second)
        .unwrap();
    assert!(chosen.follow_source_attachment);
    let life = t.game().state.players[P0.index()].life;
    t.act(Action::ChooseResolvedDamageReplacement { effect: chosen.id });
    assert_eq!(t.game().state.players[P0.index()].life, life);
    assert_eq!(t.game().object_view(first).damage, 0);
    assert_eq!(t.game().object_view(second).damage, 2);
}
