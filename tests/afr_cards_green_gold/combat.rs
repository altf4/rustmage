use crate::interoperability::{apply_observed, finish_resolution};
use crate::support::{cast, put, scenario, spawn};
use rustmage_core::{cards::*, engine::*};

fn take(game: &mut Game, action: Action) {
    let view = game.observe(game.actor().unwrap());
    let index = view.actions.iter().position(|a| *a == action).unwrap();
    apply_observed(game, &view, index);
}

fn declare(game: &mut Game, attackers: &[CardId]) {
    for &card in attackers {
        take(game, Action::Attack { card });
    }
    take(game, Action::FinishAttackers);
}

#[test]
fn the_declared_source_and_the_combined_power_jointly_control_three_separate_payoffs() {
    let p = Player::P1;
    for physical in [8605, 8630, 8653] {
        let mut root = scenario(p);
        let card = spawn(
            &mut root,
            p,
            Card::from_catalogue_id(physical),
            Zone::Battlefield,
        );
        let large = put(&mut root, p, "Shivan Dragon", Zone::Battlefield);
        let small = put(&mut root, p, "Llanowar Elves", Zone::Battlefield);
        root.state.step = Step::Attackers;
        root.state.pending = Pending::Attackers;
        let power = root.object_view(card).power;
        for (attackers, qualifies) in [
            ([large, small], false),
            ([card, small], false),
            ([card, large], true),
        ] {
            let mut game = root.clone();
            declare(&mut game, &attackers);
            let view = game.observe(p);
            assert_eq!(view.stack.len(), usize::from(qualifies));
            if qualifies {
                assert_eq!(
                    view.stack[0].source().unwrap().object,
                    root.object_ref(card)
                );
            }
            finish_resolution(&mut game);
            let own = game.object_view(card);
            assert_eq!(
                own.counters.get(CounterKind::PlusOne),
                u64::from(qualifies && physical == 8605)
            );
            assert_eq!(
                game.observe(p.other()).players[p.index()].cards_drawn_this_turn,
                u64::from(qualifies && physical == 8630)
            );
            let team = qualifies && physical == 8653;
            assert_eq!(
                game.object_view(large).power,
                root.object_view(large).power + i128::from(team)
            );
            assert_eq!(game.object_view(small).power, root.object_view(small).power);
            if team {
                assert_eq!(own.power, power + 1);
            }
        }
    }
}

#[test]
fn ordering_two_attack_triggers_changes_whether_the_new_attacking_token_receives_the_bonus() {
    let p = Player::P0;
    let mut root = scenario(p);
    let provider = spawn(
        &mut root,
        p,
        Card::from_catalogue_id(8653),
        Zone::Battlefield,
    );
    let maker = put(
        &mut root,
        p,
        "Adeline, Resplendent Cathar",
        Zone::Battlefield,
    );
    let giant = put(&mut root, p, "Hill Giant", Zone::Battlefield);
    let elf = put(&mut root, p, "Llanowar Elves", Zone::Battlefield);
    root.state.step = Step::Attackers;
    root.state.pending = Pending::Attackers;
    declare(&mut root, &[provider, giant, elf]);
    for bottom in [provider, maker] {
        let mut g = root.clone();
        let pending = g.observe(p);
        let trigger = pending
            .waiting_triggers
            .iter()
            .find(|item| item.source().is_some_and(|s| s.id == bottom))
            .unwrap();
        take(&mut g, Action::PutTrigger { id: trigger.id });
        finish_resolution(&mut g);
        let view = g.observe(p.other());
        let tokens: Vec<_> = view
            .objects
            .iter()
            .filter(|o| o.is_token() && view.attackers.contains(&o.id))
            .collect();
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].power, if bottom == provider { 2 } else { 1 });
        assert_eq!(tokens[0].toughness, 1);
        assert_eq!(view.attackers.len(), 4);
        assert_eq!(g.declared_attackers_this_turn(p), 3);
    }
}

#[test]
fn the_end_step_counts_a_death_once_and_the_reward_follows_the_original_incarnation() {
    let p = Player::P0;
    for deaths in 0..=2 {
        let mut game = scenario(p);
        game.state.step = Step::Main2;
        let creature = spawn(
            &mut game,
            p,
            Card::from_catalogue_id(8593),
            Zone::Battlefield,
        );
        for owner in [p.other(), p].into_iter().take(deaths) {
            let target = put(&mut game, owner, "Hill Giant", Zone::Battlefield);
            let removal = put(&mut game, p, "Murder", Zone::Hand);
            cast(&mut game, removal, Some(Target::Card(target)));
            finish_resolution(&mut game);
            assert_eq!(game.object_view(target).zone, Zone::Graveyard);
        }
        take(&mut game, Action::Pass);
        take(&mut game, Action::Pass);
        let view = game.observe(p.other());
        assert_eq!(view.step, Step::End);
        assert_eq!(view.stack.len(), usize::from(deaths > 0));
        if deaths > 0 {
            assert_eq!(
                view.stack[0].source().unwrap().object,
                game.object_ref(creature)
            );
            let mut stale = game.clone();
            let blink = put(&mut stale, p, "Scrollshift", Zone::Hand);
            cast(&mut stale, blink, Some(Target::Card(creature)));
            finish_resolution(&mut stale);
            assert_ne!(stale.object_ref(creature), game.object_ref(creature));
            assert_eq!(
                stale
                    .object_view(creature)
                    .counters
                    .get(CounterKind::PlusOne),
                0
            );
        }
        finish_resolution(&mut game);
        assert_eq!(
            game.object_view(creature)
                .counters
                .get(CounterKind::PlusOne),
            u64::from(deaths > 0)
        );
    }
}
