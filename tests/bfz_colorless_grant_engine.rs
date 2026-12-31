use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

#[path = "support/bfz_colorless_grant.rs"]
mod grant;

#[test]
fn colorless_activation_freezes_the_cohort_but_uses_the_recipients_live_power() {
    const COLORLESS: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::CREATURE),
            &[Instruction::SetColors {
                subject: Subject::Targets,
                colors: ColorValue::Fixed(0),
                duration: AnimationDuration::EndOfTurn,
            }],
        ),
        ..CardRules::EMPTY
    };
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Divination, &grant::GRANT), (opt, &COLORLESS)]);
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let caster = spawn(&mut game, player, Card::Divination, Zone::Hand);
    let recipient = put(&mut game, player, "Circuit Mender", Zone::Battlefield);
    let sick = put(&mut game, player, "Ornithopter", Zone::Battlefield);
    game.state.objects[sick as usize].summoning_sick = true;
    let colored = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let opposing = put(&mut game, enemy, "Circuit Mender", Zone::Battlefield);
    let target = put(&mut game, enemy, "Aegis Turtle", Zone::Battlefield);
    let late = put(&mut game, player, "Ornithopter", Zone::Hand);
    let color_spell = put(&mut game, player, "Cerulean Wisps", Zone::Hand);
    let colorless_spell = spawn(&mut game, player, opt, Zone::Hand);
    let boost = put(&mut game, player, "Giant Growth", Zone::Hand);

    cast(&mut game, caster, None);
    settle(&mut game);
    assert_eq!(game.object_view(caster).zone, Zone::Graveyard);
    let grants = game.observe(player).self_granted_abilities.unwrap();
    assert_eq!(
        grants
            .iter()
            .map(|entry| entry.recipient)
            .collect::<Vec<_>>(),
        [game.object_ref(recipient), game.object_ref(sick)]
    );
    let stamp = grants[0].timestamp;
    assert!(grants.iter().all(|entry| entry.timestamp == stamp));

    cast(&mut game, late, None);
    settle(&mut game);
    cast(&mut game, color_spell, Some(Target::Card(recipient)));
    settle(&mut game);
    cast(&mut game, colorless_spell, Some(Target::Card(colored)));
    settle(&mut game);
    assert_ne!(game.object_view(recipient).colors, 0);
    assert_eq!(game.object_view(colored).colors, 0);
    let activation = |source| Action::AnnounceSelfGrantedAbility {
        source,
        grant_timestamp: stamp,
        counter_payment: Counters::default(),
    };
    for excluded in [sick, colored, opposing, late] {
        let rejected = activation(game.object_ref(excluded));
        reject(&mut game, rejected);
    }
    let source = game.object_ref(recipient);
    act(&mut game, activation(source));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(enemy),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert!(game.object_view(recipient).tapped);
    let snapshot = game.snapshot();
    settle(&mut game);
    assert_eq!(game.object_view(target).damage, 2);
    game.restore(&snapshot).unwrap();
    cast(&mut game, boost, Some(Target::Card(recipient)));
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);

    game.finish_cleanup();
    assert!(game.observe(player).self_granted_abilities.is_none());
}
