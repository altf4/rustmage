//! A static ability can grant its source a mana ability that other effects can acquire.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const GREEN: [u32; 6] = [0, 0, 0, 0, 1, 0];
const DOUBLE_GREEN: [u32; 6] = [0, 0, 0, 0, 2, 0];
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::SourceConditionalTapMana {
        condition: StatValue::SourceModified,
        production: ManaProduction::Fixed(DOUBLE_GREEN),
    }],
}];
const DONOR: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed(GREEN))],
    }],
    static_groups: GROUPS,
    extras: &CardExtras {
        static_ability_groups: GROUPS,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn unmodified_marvin_inherits_double_green_from_a_modified_donor_and_funds_a_spell() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &DONOR)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let marvin = put(
        &mut game,
        player,
        "Marvin, Murderous Mimic",
        Zone::Battlefield,
    );
    let donor = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, player, "Bear Cub", Zone::Hand);
    game.state.players[player.index()].mana = [0; 6];
    let tap = Action::TapGrantedMana {
        card: donor,
        grantor: game.object_ref(donor),
        production: DOUBLE_GREEN,
    };
    reject(&mut game, tap.clone());
    let unmodified = game.snapshot();
    game.add_counter(donor, CounterKind::Charge, 1);
    assert!(game.legal_actions().contains(&tap));
    let inherited = game
        .legal_actions()
        .into_iter()
        .find(|action| {
            matches!(action, Action::AnnounceInheritedMana { source, production, .. }
            if source.card == marvin && *production == DOUBLE_GREEN)
        })
        .unwrap();
    let modified = game.snapshot();
    game.restore(&unmodified).unwrap();
    reject(&mut game, inherited.clone());
    game.restore(&modified).unwrap();
    // Only Marvin can fund the cast. Tapping the donor doesn't turn off the grant.
    game.state.objects[donor as usize].tapped = true;
    reject(&mut game, Action::AnnounceCast { card: spell });
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == inherited)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, inherited);
    assert_eq!(game.snapshot(), indexed.snapshot());
    if game.state.players[player.index()].mana != DOUBLE_GREEN {
        pay(&mut game);
    }
    assert_eq!(game.state.players[player.index()].mana, DOUBLE_GREEN);
    assert!(game.object_view(marvin).tapped);
    act(&mut game, Action::AnnounceCast { card: spell });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
}

#[test]
fn cauldron_recipient_gets_only_the_printed_single_green_from_the_exiled_card() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &DONOR)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let cauldron = put(
        &mut game,
        player,
        "Agatha's Soul Cauldron",
        Zone::Battlefield,
    );
    let recipient = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let donor = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: cauldron,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(donor),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Exile);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);
    let abilities = game.observe(player).borrowed_abilities;
    assert_eq!(abilities.len(), 1);
    let row = abilities[0];
    assert_eq!(row.exiled, game.object_ref(donor));
    assert_eq!(row.source, game.object_ref(recipient));
    assert_eq!(row.ability, 0);
    game.state.players[player.index()].mana = [0; 6];
    let activate = |production| Action::AnnounceBorrowedMana {
        card: recipient,
        exiled: row.exiled,
        ability: row.ability,
        counter_payment: Counters::default(),
        production,
    };
    reject(&mut game, activate(DOUBLE_GREEN));
    act(&mut game, activate(GREEN));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.state.players[player.index()].mana, GREEN);
    assert!(game.object_view(recipient).tapped);
}
